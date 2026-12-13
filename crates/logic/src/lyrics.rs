//! Looking up lyrics and ranking the answers.

use std::sync::Arc;

use lyrics::romanize::{Romanizer, Scripts};
use music::{LyricsHit, LyricsProvider, LyricsQuery};

/// Hits sent to a lookup, with the provider that has now answered. Hits held from an earlier
/// lookup come with no provider.
pub type Reply = (Option<&'static str>, Vec<LyricsHit>);

/// Where `source` stands in the user's priority. Sources missing from it come last.
pub fn rank_in(priority: &[String], source: &str) -> usize {
    priority
        .iter()
        .position(|name| name == source)
        .unwrap_or(priority.len())
}

/// Ranks and shapes matching sheets, with romanization in every supported script.
pub fn ordered(
    query: &LyricsQuery,
    hits: Vec<LyricsHit>,
    priority: &[String],
    worded_first: bool,
) -> Vec<LyricsHit> {
    ordered_with_romanizer(
        query,
        hits,
        priority,
        worded_first,
        &mut Romanizer::new(Scripts::ALL),
    )
}

/// Ranks matching sheets by source priority, then shapes and romanizes the sheets that survive.
pub fn ordered_with_romanizer(
    query: &LyricsQuery,
    hits: Vec<LyricsHit>,
    priority: &[String],
    worded_first: bool,
    romanizer: &mut Romanizer,
) -> Vec<LyricsHit> {
    let mut ranked = lyrics::rank_with_priority(query, hits, priority, worded_first);
    lyrics::reshape(&mut ranked);
    romanizer.hits(&mut ranked);
    ranked
}

/// Whether a source still to answer could take the place of `shown`, the hit on display. The
/// best kind of lyrics can only lose to a source ranked higher, anything else to whichever
/// source answers next.
pub fn awaits_better(
    query: &LyricsQuery,
    shown: &LyricsHit,
    pending: &[&str],
    priority: &[String],
    worded_first: bool,
) -> bool {
    let place = match lyrics::best_kind(query, &shown.lyrics, worded_first) {
        true => rank_in(priority, shown.source),
        false => usize::MAX,
    };
    pending.iter().any(|name| rank_in(priority, name) < place)
}

/// Reads the file before going online. The online source only supplies plain lyrics, so
/// a usable, complete synced sheet already wins under either timing preference. Only sources
/// that actually replied belong in the cache, even when their answer was empty.
pub async fn gather(
    mut providers: Vec<Arc<dyn LyricsProvider>>,
    query: LyricsQuery,
    sender: tokio::sync::mpsc::UnboundedSender<Reply>,
) -> anyhow::Result<Vec<&'static str>> {
    providers.sort_by_key(|provider| provider.name() != lyrics::LOCAL);
    let mut answered = Vec::new();
    for provider in providers {
        let name = provider.name();
        let result = tokio::select! {
            biased;
            _ = sender.closed() => break,
            result = provider.search(&query) => result,
        };
        let mut found = match result {
            Ok(found) => {
                answered.push(name);
                found
            }
            Err(error) => {
                log::warn!("lyrics: {name} did not answer: {error:#}");
                Vec::new()
            }
        };
        found.retain(|hit| lyrics::matched(&query, hit));
        log::debug!(
            "lyrics: {name} returned {} matching answer(s) for {}",
            found.len(),
            query.title
        );
        let complete = name == lyrics::LOCAL
            && found.iter().any(|hit| {
                lyrics::eligible(&query, hit) && lyrics::best_kind(&query, &hit.lyrics, false)
            });
        if sender.send((Some(name), found)).is_err() || complete {
            break;
        }
    }
    Ok(answered)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use async_trait::async_trait;
    use music::Lyrics;

    use super::*;

    struct Source(&'static str, Option<Lyrics>);

    #[async_trait]
    impl LyricsProvider for Source {
        fn name(&self) -> &'static str {
            self.0
        }

        async fn search(&self, query: &LyricsQuery) -> anyhow::Result<Vec<LyricsHit>> {
            let Some(sheet) = &self.1 else {
                anyhow::bail!("unreadable file");
            };
            Ok(vec![lyrics::catalog::hit(self.0, query, sheet.clone())])
        }
    }

    /// Register the remote source first to exercise lookup order independently of registration.
    async fn lookup(sheet: Option<Lyrics>) -> (Vec<&'static str>, Vec<&'static str>) {
        let query = LyricsQuery {
            title: "Title".into(),
            artist: "Artist".into(),
            duration: Duration::from_secs(60),
            ..Default::default()
        };
        let (sender, mut replies) = tokio::sync::mpsc::unbounded_channel();
        let answered = gather(
            vec![
                Arc::new(Source("online", Some(lyrics::plain("online")))),
                Arc::new(Source(lyrics::LOCAL, sheet)),
            ],
            query,
            sender,
        )
        .await
        .unwrap();
        let mut queried = Vec::new();
        while let Some((Some(source), _)) = replies.recv().await {
            queried.push(source);
        }
        (queried, answered)
    }

    #[tokio::test]
    async fn complete_local_timing_skips_the_online_lookup_and_cache_entry() {
        let sheet = Lyrics::Synced {
            lines: lyrics::lrc::parse("[00:00]Opening\n[00:55]Ending").into(),
        };
        let (queried, answered) = lookup(Some(sheet)).await;
        assert_eq!(queried, [lyrics::LOCAL]);
        assert_eq!(answered, [lyrics::LOCAL]);
    }

    #[tokio::test]
    async fn incomplete_or_failed_files_still_try_online() {
        let short = Lyrics::Synced {
            lines: lyrics::lrc::parse("[00:00]Opening\n[00:05]Verse").into(),
        };
        for sheet in [short, lyrics::plain("plain"), lyrics::plain("")] {
            let (queried, answered) = lookup(Some(sheet)).await;
            assert_eq!(queried, [lyrics::LOCAL, "online"]);
            assert_eq!(answered, queried);
        }
        let (queried, answered) = lookup(None).await;
        assert_eq!(queried, [lyrics::LOCAL, "online"]);
        assert_eq!(answered, ["online"]);
    }
}
