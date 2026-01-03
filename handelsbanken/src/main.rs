use std::io::BufRead;

use calamine::Reader;
use clap::Parser;

#[derive(Debug, Parser)]
struct Opts {
    input: std::path::PathBuf,
    output: std::path::PathBuf,
    /// Number of rows to display for user to choose starting row
    /// for data
    #[clap(long, default_value_t = 15)]
    starting_rows: usize,
    /// Append to output file
    #[clap(long, default_value_t = false)]
    append: bool,
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let opts = Opts::parse();
    let mut xlx: calamine::Xlsx<_> = calamine::open_workbook(opts.input)?;
    // For now, only handle one sheet
    let sheets = xlx.sheet_names();
    if sheets.len() != 1 {
        return Err(anyhow::anyhow!("Can ony handle a single sheet"));
    }
    let sheet = xlx.worksheet_range(&sheets[0])?;
    let (rows, cols) = sheet.get_size();
    if cols < 3 {
        return Err(anyhow::anyhow!("Need at least 3 columns to parse"));
    }

    // Assume we have data starting in the first 10 rows
    for row in 0..rows.min(opts.starting_rows) {
        print!("{row} -  ");
        for col in 0..10 {
            if let Some(data) = sheet.get_value((row as u32, col)) {
                print!("{data}  ");
            }
        }
        println!();
    }
    println!();
    println!("Please choose starting row or 'q' to quit.");
    let mut input = String::new();
    std::io::stdin().lock().read_line(&mut input)?;
    let input = input.trim();
    if "q" == input {
        return Ok(());
    }
    let start_row: usize = input.parse()?;
    tracing::info!("Starting at row {start_row}");
    let mut transactions = Vec::new();
    for row in start_row..rows {
        // In HB col 0 is the date
        // col 2 is the party
        // col 3 is the transaction amount
        let date = sheet
            .get_value((row as _, 0))
            .ok_or_else(|| anyhow::anyhow!("Failed to read date for row: {row}"))?
            .to_string();
        let date = chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")?;

        let party = sheet
            .get_value((row as _, 2))
            .ok_or_else(|| anyhow::anyhow!("Failed to read party for row: {row}"))?
            .to_string();

        let amount = sheet
            .get_value((row as _, 3))
            .ok_or_else(|| anyhow::anyhow!("Failed to read amount for row: {row}"))?
            .to_string();
        let amount: f32 = amount.parse()?;
        transactions.push(economy_import_format::Transaction {
            date,
            party,
            amount,
        });
    }
    let mut w = std::fs::OpenOptions::new();
    w.write(true).create(true);
    if opts.append {
        w.append(true)
    } else {
        w.truncate(true)
    };
    let w = w.open(&opts.output)?;
    economy_import_format::store_transactions(w, &transactions);
    println!("Wrote {} transactions", transactions.len());
    Ok(())
}
