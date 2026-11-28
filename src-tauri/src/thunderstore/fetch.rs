use core::str;
use std::{
    collections::HashSet,
    io::Read,
    sync::LazyLock,
    time::{Duration, Instant},
};

use bytes::Bytes;
use eyre::{Context, Result};
use flate2::read::GzDecoder;
use indexmap::IndexMap;
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc;
use tracing::{debug, error, info, warn};

use uuid::Uuid;

use crate::{
    game::Game,
    logger,
    state::ManagerExt,
    thunderstore::{Backend, PackageListing},
};

pub(super) async fn fetch_package_loop(game: Game, app: AppHandle) {
    const FETCH_INTERVAL: Duration = Duration::from_secs(60 * 15);

    let mut is_first = true;

    loop {
        let fetch_automatically = app.lock_prefs().fetch_mods_automatically;

        // always fetch once, even if the setting is turned off
        if !fetch_automatically && !is_first {
            info!("automatic fetch cancelled by user setting");
            break;
        };

        if let Err(err) = loop_iter(game, &mut is_first, &app).await {
            logger::log_webview_err("Error while fetching packages from Thunderstore", err, &app);
        }

        tokio::time::sleep(FETCH_INTERVAL).await;
    }

    async fn loop_iter(game: Game, is_first: &mut bool, app: &AppHandle) -> Result<()> {
        if app.lock_thunderstore().is_fetching {
            warn!("automatic fetch cancelled due to ongoing fetch");
            return Ok(());
        }

        let result = fetch_packages(game, *is_first, app).await;

        let mut state = app.lock_thunderstore();

        state.is_fetching = false;
        state.packages_fetched |= result.is_ok();

        *is_first &= result.is_err();

        // notify frontend to show any mod updates that were just fetched
        app.lock_manager().active_profile().notify_frontend(app)?;

        result
    }
}

const EXCLUDED_PACKAGES_STR: &str = include_str!("../../excluded_packages.txt");

static EXCLUDED_PACKAGES: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    EXCLUDED_PACKAGES_STR
        .split('\n')
        .map(|line| line.trim())
        .collect()
});

pub(super) async fn fetch_packages(
    game: Game,
    write_directly: bool,
    app: &AppHandle,
) -> Result<()> {
    let start_time = Instant::now();

    let mut package_buffer = IndexMap::new();
    let mut package_count = 0;

    for backend in Backend::all(game) {
        let result = fetch_backend(
            backend,
            game,
            write_directly,
            &mut package_buffer,
            &mut package_count,
            app,
        )
        .await;

        let Err(err) = result else { continue };

        if backend == Backend::Thunderstore {
            return Err(err);
        }

        // a second backend being down should not take Thunderstore mods with it,
        // nor drop the packages it gave on the previous fetch
        warn!(
            "failed to fetch packages from {}: {:#}",
            backend.name(),
            err
        );

        if !write_directly {
            let state = app.lock_thunderstore();
            package_buffer.extend(
                state
                    .packages
                    .iter()
                    .filter(|(_, package)| package.backend == backend)
                    .map(|(uuid, package)| (*uuid, package.clone())),
            );
        }
    }

    let mut state = app.lock_thunderstore();

    state.packages_fetched = true;
    state.is_fetching = false;

    if !write_directly {
        state.packages = package_buffer;
    }

    debug!(
        "fetched {} packages for {} in {:?}",
        state.packages.len(),
        game.slug,
        start_time.elapsed()
    );

    app.emit("status_update", None::<String>).ok();

    Ok(())
}

async fn fetch_backend(
    backend: Backend,
    game: Game,
    write_directly: bool,
    package_buffer: &mut IndexMap<Uuid, PackageListing>,
    package_count: &mut usize,
    app: &AppHandle,
) -> Result<()> {
    let bytes = app
        .http()
        .get(backend.index_url(game))
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    let urls: Vec<String> = serde_json::from_reader(GzDecoder::new(&bytes[..]))?;

    // Hexium mirrors many Thunderstore packages under the same uuid and name,
    // so only packages Thunderstore does not have are taken from it
    let mirrored: HashSet<String> = if backend == Backend::Thunderstore {
        HashSet::new()
    } else {
        let state;
        let packages = if write_directly {
            state = app.lock_thunderstore();
            &state.packages
        } else {
            &*package_buffer
        };
        packages
            .values()
            .filter(|package| package.backend == Backend::Thunderstore)
            .map(|package| package.full_name().to_owned())
            .collect()
    };

    let (tx, mut rx) = mpsc::channel(urls.len().max(1));

    let handle = app.to_owned();
    tokio::spawn(async move {
        if let Err(err) = fetch_chunks(tx, urls, handle).await {
            error!("failed to request package listing chunks: {:#}", err);
        }
    });

    while let Some(chunk) = rx.recv().await {
        let mut text = String::new();
        let mut decoder = GzDecoder::new(&chunk[..]);
        decoder.read_to_string(&mut text)?;

        let packages: Vec<PackageListing> = serde_json::from_str(&text)?;

        let mut state = write_directly.then(|| app.lock_thunderstore());
        let target = match &mut state {
            Some(state) => &mut state.packages,
            None => &mut *package_buffer,
        };

        let packages = packages
            .into_iter()
            .filter(|package| {
                !EXCLUDED_PACKAGES
                    .iter()
                    .any(|excluded| package.full_name() == *excluded)
            })
            .filter(|package| {
                backend == Backend::Thunderstore
                    || !(mirrored.contains(package.full_name())
                        || target
                            .get(&package.uuid)
                            .is_some_and(|existing| existing.backend == Backend::Thunderstore))
            })
            .map(|mut package| {
                package.backend = backend;
                if backend == Backend::Thunderstore {
                    for version in &mut package.versions {
                        version.icon = None;
                    }
                }
                (package.uuid, package)
            })
            .collect::<Vec<_>>();

        let prev_count = target.len();
        target.extend(packages);
        *package_count += target.len() - prev_count;
        drop(state);

        app.emit(
            "status_update",
            Some(format!(
                "Fetching mods from {}... {package_count}",
                backend.name()
            )),
        )
        .ok();
    }

    return Ok(());

    async fn fetch_chunks(
        tx: mpsc::Sender<Bytes>,
        urls: Vec<String>,
        app: AppHandle,
    ) -> Result<()> {
        for url in urls {
            let bytes = app
                .http()
                .get(url)
                .send()
                .await?
                .error_for_status()?
                .bytes()
                .await?;
            tx.send(bytes)
                .await
                .context("chunk channel closed too early")?;
        }

        Ok(())
    }
}

pub async fn wait_for_fetch(app: &AppHandle) {
    loop {
        if app.lock_thunderstore().packages_fetched() {
            return;
        }

        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
