fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_true() {
        assert_eq!(true, true);
    }
}