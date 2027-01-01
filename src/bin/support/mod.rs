use std::{env, io};

use clap::CommandFactory;
use clap_complete::{Shell, generate};

pub(crate) fn generate_docs<C: CommandFactory>(bin_name: &'static str) -> io::Result<bool> {
    let env_prefix = bin_name.to_ascii_uppercase().replace('-', "_");
    if let Ok(shell) = env::var(format!("{env_prefix}_COMPLETE")) {
        let mut command = C::command();
        let mut out = io::stdout().lock();
        if shell == "nushell" {
            generate(
                clap_complete_nushell::Nushell,
                &mut command,
                bin_name,
                &mut out,
            );
        } else {
            let shell = shell
                .parse::<Shell>()
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
            generate(shell, &mut command, bin_name, &mut out);
        }
        return Ok(true);
    }

    if let Some(output_dir) = env::var_os(format!("{env_prefix}_GENERATE_MAN_TO")) {
        clap_mangen::generate_to(C::command().name(bin_name), output_dir)?;
        return Ok(true);
    }

    Ok(false)
}
