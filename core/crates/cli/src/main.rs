use inquire::Text;
use suggest::{InputContext, Suggester};

fn main() {
    let suggester = Suggester::new().unwrap();
    let mut ctx = InputContext::default();

    loop {
        let prefix = Text::new("Enter the prefix").prompt().unwrap();
        let suggestions = suggester.suggest_with_scores(&ctx, &prefix);

        for (suggestion, score) in &suggestions {
            println!("{:1.6}: {}", score, suggestion);
        }

        if let Some((first, _)) = suggestions.first() {
            ctx.push_preceding_word(first.to_string());
        }
    }
}
