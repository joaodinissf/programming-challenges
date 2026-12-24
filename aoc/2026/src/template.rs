const DAY: u8 = 0;

type Input = Vec<String>;

fn parse(input: &str) -> Input {
    input.lines().map(str::to_owned).collect()
}

fn part1(_input: &Input) -> String {
    "TODO".to_string()
}

fn part2(_input: &Input) -> String {
    "TODO".to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    aoc_2026::run(DAY, parse, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(&aoc_2026::example(DAY))), "?");
    }

    #[test]
    #[ignore = "part 2 is not unlocked yet"]
    fn part2_example() {
        assert_eq!(part2(&parse(&aoc_2026::example(DAY))), "?");
    }
}
