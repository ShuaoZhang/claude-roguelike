use crate::persistence::save::SaveData;

pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let save = SaveData::load();

    println!("Claude Roguelike - Lifetime Stats");
    println!("==================================");
    println!();
    println!("  Sessions:        {}", save.total_sessions);
    println!("  Tool Calls:      {}", save.total_tool_calls);
    println!("  Enemies Killed:  {}", save.total_enemies_killed);
    println!("  Total Score:     {}", save.total_score);
    println!("  Highest Combo:   {}", save.highest_combo);
    println!("  Daily Streak:    {}", save.daily_streak);
    println!();

    if save.high_scores.is_empty() {
        println!("  No high scores yet. Play a session!");
    } else {
        println!("  Top Sessions:");
        println!("  {:<4} {:<12} {:<8} {:<8} {:<6}", "#", "Score", "Combo", "Waves", "Date");
        println!("  {}", "-".repeat(42));
        for (i, record) in save.high_scores.iter().take(10).enumerate() {
            println!(
                "  {:<4} {:<12} {:<8} {:<8} {}",
                i + 1,
                record.score,
                record.max_combo,
                record.waves_cleared,
                &record.date[..10.min(record.date.len())]
            );
        }
    }

    println!();
    Ok(())
}
