use alphabetic_ime_suggest::{InputContext, Suggester};
use inquire::Text;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let suggester = Suggester::new()?;
    let mut ctx = InputContext::default();

    loop {
        let prefix = Text::new("Enter the prefix").prompt()?;
        let suggestions = suggester.suggest_with_scores(&ctx, &prefix);

        for (suggestion, score) in &suggestions {
            println!("{:1.6}: {}", score, suggestion);
        }

        if let Some((first, _)) = suggestions.first() {
            ctx.push_preceding_word(first.to_string());
        }
    }
}
