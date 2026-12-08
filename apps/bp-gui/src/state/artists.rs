//! Artist tiles: each artist with album and track counts and up to four covers.

use std::collections::HashMap;

use crate::backend::{Album, AlbumId, ArtistId, LibrarySource, Track};

/// The most covers a tile's mosaic shows.
pub const MOSAIC_COVERS: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct ArtistTile {
    pub id: ArtistId,
    pub name: String,
    pub albums: usize,
    pub tracks: usize,
    /// Up to [`MOSAIC_COVERS`] of the artist's albums, newest first, whose art makes
    /// the tile's mosaic.
    pub covers: Vec<AlbumId>,
}

/// `albums` newest first: by year, latest first, undated albums last; ties keep their
/// order.
pub fn newest_first(albums: &mut [Album]) {
    albums.sort_by_key(|a| std::cmp::Reverse(a.year.map_or(0, |y| u32::from(y) + 1)));
}

/// One tile per artist, in `artists()` order; one pass over all albums.
pub fn artist_tiles(lib: &dyn LibrarySource) -> Vec<ArtistTile> {
    let mut by_artist: HashMap<ArtistId, Vec<Album>> = HashMap::new();
    for album in lib.albums(None) {
        by_artist.entry(album.artist_id).or_default().push(album);
    }
    lib.artists()
        .into_iter()
        .map(|(id, name)| {
            let mut albums = by_artist.remove(&id).unwrap_or_default();
            newest_first(&mut albums);
            ArtistTile {
                id,
                name,
                albums: albums.len(),
                tracks: albums.iter().map(|a| lib.tracks(a.id).len()).sum(),
                covers: albums.iter().take(MOSAIC_COVERS).map(|a| a.id).collect(),
            }
        })
        .collect()
}

/// An artist's page: their albums newest first, and every track of them in that order,
/// each with the index of its album in `albums`.
#[derive(Debug, Clone)]
pub struct ArtistPage {
    pub id: ArtistId,
    pub name: String,
    pub albums: Vec<Album>,
    pub tracks: Vec<(Track, usize)>,
}

/// The page of artist `id`; `None` when the library has no such artist.
pub fn artist_page(lib: &dyn LibrarySource, id: ArtistId) -> Option<ArtistPage> {
    let name = lib.artists().into_iter().find(|(a, _)| *a == id)?.1;
    let mut albums = lib.albums(Some(id));
    newest_first(&mut albums);
    let tracks = albums
        .iter()
        .enumerate()
        .flat_map(|(i, a)| lib.tracks(a.id).into_iter().map(move |t| (t, i)))
        .collect();
    Some(ArtistPage {
        id,
        name,
        albums,
        tracks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::index::MemLibrary;
    use crate::backend::index::ScannedTrack;
    use crate::state::support::testutil::pcm;
    use std::path::PathBuf;
    use std::time::Duration;

    fn st(artist: &str, album: &str) -> ScannedTrack {
        st_n(artist, album, None, 1)
    }

    fn st_n(artist: &str, album: &str, year: Option<u16>, n: u16) -> ScannedTrack {
        ScannedTrack {
            compilation: false,
            modified_ns: 0,
            path: PathBuf::from(format!("/m/{artist}/{album}/{n}.flac")),
            album_artist: Some(artist.into()),
            artist: None,
            album: Some(album.into()),
            title: Some("t".into()),
            year,
            disc: None,
            number: Some(n),
            source: pcm(44_100, 16),
            duration: Duration::from_secs(1),
        }
    }

    fn lib() -> MemLibrary {
        MemLibrary::new(
            vec![
                st("Miles", "Kob"),
                st("Miles", "Sketches"),
                st("Coltrane", "Giant"),
            ],
            vec![],
        )
    }

    #[test]
    fn tiles_count_albums_and_take_their_covers() {
        let lib = lib();
        let tiles = artist_tiles(&lib);
        let albums = lib.albums(None);
        let first = |artist: &str| albums.iter().find(|a| a.artist == artist).unwrap().id;
        let names: Vec<_> = tiles.iter().map(|t| (t.name.as_str(), t.albums)).collect();
        assert_eq!(names, vec![("Coltrane", 1), ("Miles", 2)]);
        assert_eq!(tiles[1].covers.len(), 2);
        assert_eq!(tiles[0].covers, vec![first("Coltrane")]);
    }

    #[test]
    fn a_tile_takes_up_to_four_covers_newest_first_and_counts_tracks() {
        let lib = MemLibrary::new(
            vec![
                st_n("Miles", "Undated", None, 1),
                st_n("Miles", "Kind of Blue", Some(1959), 1),
                st_n("Miles", "Kind of Blue", Some(1959), 2),
                st_n("Miles", "Bitches Brew", Some(1970), 1),
                st_n("Miles", "Sketches", Some(1960), 1),
                st_n("Miles", "Birth", Some(1957), 1),
            ],
            vec![],
        );
        let tiles = artist_tiles(&lib);
        let albums = lib.albums(None);
        let id = |title: &str| albums.iter().find(|a| a.title == title).unwrap().id;
        assert_eq!(tiles[0].albums, 5);
        assert_eq!(tiles[0].tracks, 6);
        assert_eq!(
            tiles[0].covers,
            vec![
                id("Bitches Brew"),
                id("Sketches"),
                id("Kind of Blue"),
                id("Birth")
            ]
        );
    }

    #[test]
    fn an_artist_page_lists_albums_newest_first_and_every_track_with_its_album() {
        let lib = MemLibrary::new(
            vec![
                st_n("Miles", "Kind of Blue", Some(1959), 1),
                st_n("Miles", "Kind of Blue", Some(1959), 2),
                st_n("Miles", "Bitches Brew", Some(1970), 1),
                st_n("Coltrane", "Giant", Some(1960), 1),
            ],
            vec![],
        );
        let miles = lib
            .artists()
            .into_iter()
            .find(|(_, n)| n == "Miles")
            .unwrap()
            .0;
        let page = artist_page(&lib, miles).unwrap();
        assert_eq!(page.name, "Miles");
        let titles: Vec<_> = page.albums.iter().map(|a| a.title.as_str()).collect();
        assert_eq!(titles, ["Bitches Brew", "Kind of Blue"]);
        let tracks: Vec<_> = page
            .tracks
            .iter()
            .map(|(t, a)| (page.albums[*a].title.as_str(), t.number))
            .collect();
        assert_eq!(
            tracks,
            [
                ("Bitches Brew", 1),
                ("Kind of Blue", 1),
                ("Kind of Blue", 2)
            ]
        );
    }

    #[test]
    fn an_unknown_artist_has_no_page() {
        let lib = lib();
        let gone = ArtistId(u64::MAX);
        assert!(artist_page(&lib, gone).is_none());
    }

    #[test]
    fn reads_albums_once() {
        let lib = lib();
        artist_tiles(&lib);
        assert_eq!(lib.album_reads(), 1);
    }
}
