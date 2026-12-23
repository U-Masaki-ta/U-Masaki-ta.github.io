/// 公開する画像のタイトルと代替テキストを保持する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Photo {
    pub src: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub alt: &'static str,
}

/// 許可された写真だけを追加する。位置情報・個人情報のあるEXIFは公開前に除去する。
pub const PHOTOS: &[Photo] = &[
    Photo {
        src: "photos/wheel.jpg",
        title: "観覧車と青空",
        category: "街・風景",
        alt: "青空を背景に、見上げた観覧車と赤いジェットコースター",
    },
    Photo {
        src: "photos/brick.jpg",
        title: "レンガの街角",
        category: "街・建築",
        alt: "高層ビルの間にある赤レンガの建築と黄色い木々",
    },
    Photo {
        src: "photos/reflection.jpg",
        title: "水面の灯り",
        category: "夜景",
        alt: "夜の水面に青や緑のイルミネーションと塔の光が映る風景",
    },
];

#[derive(Clone, Copy)]
pub enum Direction {
    Previous,
    Next,
}

/// 表示範囲の外へ移動しない。0件や無効な位置も安全に扱う。
pub fn adjacent(index: usize, count: usize, direction: Direction) -> Option<usize> {
    if index >= count {
        return None;
    }
    match direction {
        Direction::Previous => index.checked_sub(1),
        Direction::Next => index.checked_add(1).filter(|&next| next < count),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_invalid_index_cannot_move() {
        assert_eq!(adjacent(0, 0, Direction::Next), None);
        assert_eq!(adjacent(3, 3, Direction::Previous), None);
        assert_eq!(adjacent(usize::MAX, 1, Direction::Next), None);
    }

    #[test]
    fn one_photo_cannot_move() {
        assert_eq!(adjacent(0, 1, Direction::Next), None);
        assert_eq!(adjacent(0, 1, Direction::Previous), None);
    }

    #[test]
    fn navigation_does_not_wrap() {
        assert_eq!(adjacent(0, 3, Direction::Previous), None);
        assert_eq!(adjacent(0, 3, Direction::Next), Some(1));
        assert_eq!(adjacent(1, 3, Direction::Previous), Some(0));
        assert_eq!(adjacent(1, 3, Direction::Next), Some(2));
        assert_eq!(adjacent(2, 3, Direction::Next), None);
    }
}
