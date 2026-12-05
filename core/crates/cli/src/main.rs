use inquire::Text;
use suggest::Suggester;

fn main() {
    let suggester = Suggester::new().unwrap();

    loop {
        let prefix = Text::new("Enter the prefix").prompt().unwrap();
        let suggestions = suggester.suggest_with_scores(&prefix);
        for (suggestion, score) in suggestions {
            println!("{:1.6}: {}", score, suggestion);
        }
    }
}
