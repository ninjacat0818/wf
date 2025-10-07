mod args;
mod env;
mod step_id;
mod step_if;
mod step_name;
mod uses;
mod with;

#[cfg(not(feature = "std"))]
use alloc::{string::String, vec::Vec};
pub use args::*;
pub use env::*;
pub use step_id::*;
pub use step_if::*;
pub use step_name::*;
pub use uses::*;
pub use with::*;

#[derive(Debug, PartialEq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Step {
    pub id: Option<StepId>,
    pub r#if: Option<StepIf>,
    pub name: Option<StepName>,
    pub uses: Option<Uses>,
    pub with: Option<With>,
    pub args: Option<Args>,
    pub env: Option<Env>,
}

#[cfg(feature = "serde_yaml")]
impl From<&str> for Step {
    fn from(value: &str) -> Self {
        serde_yaml::from_str(value).unwrap()
    }
}

impl Step {
    pub fn env_and_args_replaced<E>(
        &self,
        replacer: &mut impl FnMut(&mut String) -> Result<(), E>,
    ) -> Result<(Option<Env>, Option<Args>), E>
    where
        E: core::error::Error,
    {
        Ok((
            self.replaced_env(replacer)?,
            self.chain_with_and_args_replaced(replacer)?,
        ))
    }

    fn replaced_env<E>(
        &self,
        replacer: &mut impl FnMut(&mut String) -> Result<(), E>,
    ) -> Result<Option<Env>, E>
    where
        E: core::error::Error,
    {
        self.env
            .as_ref()
            .map(|env| env.clone().into_value_replaced(replacer))
            .transpose()
    }

    fn chain_with_and_args_replaced<E>(
        &self,
        replacer: &mut impl FnMut(&mut String) -> Result<(), E>,
    ) -> Result<Option<Args>, E>
    where
        E: core::error::Error,
    {
        match (self.with.clone(), self.args.clone()) {
            (Some(with), Some(args)) => {
                let options = with.into_values_replaced_and_to_options(replacer)?;
                let chained = options
                    .into_iter()
                    .chain(args.into_replaced(replacer)?.to_vec().into_iter())
                    .collect::<Vec<String>>();
                Ok(Some(Args::from(chained)))
            }
            (Some(with), None) => Ok(Some(
                with.into_values_replaced_and_to_options(replacer)?.into(),
            )),
            (None, Some(args)) => Ok(Some(args.into_replaced(replacer)?)),
            _ => Ok(None),
        }
    }
}
