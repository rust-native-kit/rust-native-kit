pub const PAGE_COUNT: u32 = 12;

pub fn move_page(page: u32, delta: i32) -> u32 {
    page.saturating_add_signed(delta).clamp(1, PAGE_COUNT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_in_the_book() {
        assert_eq!(move_page(1, -1), 1);
        assert_eq!(move_page(1, 1), 2);
        assert_eq!(move_page(PAGE_COUNT, 1), PAGE_COUNT);
    }
}
