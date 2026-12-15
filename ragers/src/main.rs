use clap::{CommandFactory, Parser};

use crate::{
    cli::{Cli, cmd},
    error::Error,
};

mod cli;
mod context;
mod error;
mod recipients_factory;

fn main() {
    let cli = Cli::parse();
    match wrap_execution(cli) {
        Ok(_) => {
            std::process::exit(0);
        } // Execution is done
        Err(err) => {
            println!("error: {err}");
            std::process::exit(1);
        }
    }
}

fn wrap_execution(cli: Cli) -> Result<(), Error> {
    if cli.command.is_none() {
        Cli::command().print_help().unwrap();
        return Ok(());
    }

    let ctx = context::Context::new(cli)?;

    match &ctx.cli.command {
        Some(cli::Commands::Encrypt { files, no_delete }) => cmd::encrypt(&ctx, files, no_delete)?,
        Some(cli::Commands::Decrypt {
            files,
            identity,
            no_delete,
        }) => cmd::decrypt(&ctx, files, identity, no_delete)?,
        Some(cli::Commands::Edit { file, identity }) => cmd::edit(&ctx, file, identity)?,
        Some(cli::Commands::Genkey {
            use_dangerous_non_pq_key,
        }) => cmd::genkey(&ctx, use_dangerous_non_pq_key)?,
        None => panic!("can't be reached"),
    };

    Ok(())
}
