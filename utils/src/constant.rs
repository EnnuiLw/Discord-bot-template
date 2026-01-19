pub mod color {
    pub const BLURPLE: u32 = 0x7289DA;
    pub const WHITE: u32 = 0xFFFFFF;

    pub const OKAY: u32 = 0x5dbcd2;
    pub const FAIL: u32 = 0xff7761;
    pub const WARN: u32 = 0xad7805;
    pub const GRAY: u32 = 0x2b2d31;

    pub const SP_GREEN: u32 = 0x1DB954;
    pub const SP_BLACK: u32 = 0x191414;
}


pub mod spotify {
    pub use super::color::SP_BLACK as BLACK;
    pub use super::color::SP_GREEN as GREEN;

    pub const SEARCH_URL: &'static str = "https://open.spotify.com/search/";
    pub const TRACK_URL: &'static str = "https://open.spotify.com/track/";
    pub const COVER_URL: &'static str = "https://i.scdn.co/image/";
    pub const ICON_URL: &'static str = "https://encrypted-tbn0.gstatic.com/images?q=tbn:ANd9GcR0YO6IbrNn-cLRdNXXzgVH2joB7LRYJjhDOg&s";
    pub const PLACEHOLDER_MSG: &'static str = "Choose one of these you want";

    pub const CUT_COVER_STRING: usize = 8;
    pub const MAX_SONG_COUNT: usize = 4;
    pub const MAX_VISIBLE_COUNT: usize = 10;
    pub const MIN_CHOOSE: u8 = 1;
    pub const MAX_CHOOSE: u8 = 1;
}
