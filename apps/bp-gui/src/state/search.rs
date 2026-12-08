//! Search results: artists, albums and tracks matching a query.

use crate::backend::{Album, LibrarySource, Track};
use crate::state::artists::ArtistTile;

/// Most tracks listed for one query.
pub const TRACK_LIMIT: usize = 50;
/// Most artists, albums and tracks the suggestions flyout lists.
pub const ARTIST_SUGGESTIONS: usize = 3;
pub const ALBUM_SUGGESTIONS: usize = 3;
pub const TRACK_SUGGESTIONS: usize = 4;

/// A row of the suggestions flyout.
#[derive(Debug, Clone)]
pub enum Suggestion {
    Artist(ArtistTile),
    Album(Album),
    /// A track, with its album.
    Track(Track, Album),
    /// "See all results": the results page for the query.
    All,
}

/// The results page's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchTab {
    #[default]
    All,
    Tracks,
    Albums,
    Artists,
}

impl SearchTab {
    pub const ALL: [SearchTab; 4] = [
        SearchTab::All,
        SearchTab::Tracks,
        SearchTab::Albums,
        SearchTab::Artists,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SearchTab::All => "All",
            SearchTab::Tracks => "Tracks",
            SearchTab::Albums => "Albums",
            SearchTab::Artists => "Artists",
        }
    }
}

/// The flyout's rows for `r`: artists, albums and tracks, each capped, then "See all".
pub fn suggestions(r: &SearchResults) -> Vec<Suggestion> {
    let artists = r.artists.iter().take(ARTIST_SUGGESTIONS).cloned();
    let albums = r.albums.iter().take(ALBUM_SUGGESTIONS).cloned();
    let tracks = r.tracks.iter().take(TRACK_SUGGESTIONS).cloned();
    artists
        .map(Suggestion::Artist)
        .chain(albums.map(Suggestion::Album))
        .chain(tracks.map(|(t, a)| Suggestion::Track(t, a)))
        .chain(std::iter::once(Suggestion::All))
        .collect()
}

#[derive(Debug, Clone, Default)]
pub struct SearchResults {
    pub query: String,
    pub artists: Vec<ArtistTile>,
    pub albums: Vec<Album>,
    /// Each matching track with its album.
    pub tracks: Vec<(Track, Album)>,
}

impl SearchResults {
    pub fn is_empty(&self) -> bool {
        self.artists.is_empty() && self.albums.is_empty() && self.tracks.is_empty()
    }
}

/// What matches `query` by name or title; `tiles` supplies the artists' tiles.
pub fn search(lib: &dyn LibrarySource, tiles: &[ArtistTile], query: &str) -> SearchResults {
    let hits = lib.filter(query);
    SearchResults {
        query: query.to_owned(),
        artists: tiles
            .iter()
            .filter(|t| hits.artists.contains(&t.id))
            .cloned()
            .collect(),
        albums: hits.albums.iter().filter_map(|&id| lib.album(id)).collect(),
        tracks: hits
            .tracks
            .iter()
            .take(TRACK_LIMIT)
            .filter_map(|&id| {
                let t = lib.track(id)?;
                let album = lib.album(t.album)?;
                Some((t, album))
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;
    use crate::backend::index::{MemLibrary, ScannedTrack};
    use crate::state::artists::artist_tiles;
    use crate::state::support::testutil::pcm;

    fn st(artist: &str, album: &str, title: &str, n: u16) -> ScannedTrack {
        ScannedTrack {
            compilation: false,
            modified_ns: 0,
            path: PathBuf::from(format!("/m/{artist}/{album}/{title}.flac")),
            album_artist: Some(artist.into()),
            artist: None,
            album: Some(album.into()),
            title: Some(title.into()),
            year: None,
            disc: None,
            number: Some(n),
            source: pcm(44_100, 16),
            duration: Duration::from_secs(1),
        }
    }

    #[test]
    fn search_groups_hits() {
        let lib = MemLibrary::new(
            vec![
                st("Miles Davis", "Kind of Blue", "So What", 1),
                st("Miles Davis", "Kind of Blue", "Blue in Green", 3),
                st("Radiohead", "Kid A", "Idioteque", 8),
            ],
            vec![],
        );
        let tiles = artist_tiles(&lib);
        let r = search(&lib, &tiles, "blue");
        assert_eq!(r.query, "blue");
        assert!(r.artists.is_empty());
        let albums: Vec<_> = r.albums.iter().map(|a| a.title.as_str()).collect();
        assert_eq!(albums, vec!["Kind of Blue"]);
        let tracks: Vec<_> = r
            .tracks
            .iter()
            .map(|(t, a)| (t.title.as_str(), a.title.as_str()))
            .collect();
        assert_eq!(tracks, vec![("Blue in Green", "Kind of Blue")]);
        let miles = search(&lib, &tiles, "miles");
        assert_eq!(miles.artists.len(), 1);
        assert_eq!(miles.artists[0].name, "Miles Davis");
    }

    #[test]
    fn tracks_are_capped() {
        let lib = MemLibrary::new(
            (1..=60)
                .map(|n| st("A", "Loops", &format!("Loop {n}"), n))
                .collect(),
            vec![],
        );
        let r = search(&lib, &artist_tiles(&lib), "loop ");
        assert_eq!(r.tracks.len(), TRACK_LIMIT);
    }
}
