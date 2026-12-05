use inquire::Text;
use suggest::Suggester;

fn main() {
    let suggester = Suggester::new().unwrap();

    loop {
        let prefix = Text::new("Enter the prefix").prompt().unwrap();
        let suggestions = suggester.suggest(&prefix);
        for suggestion in suggestions {
            println!("{}", suggestion);
        }
    }
}
