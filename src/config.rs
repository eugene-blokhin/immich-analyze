use crate::{
    args::{Args, OverwritePolicy, ThumbnailSize},
    host_manager::HostManager,
    immich_api::ApiProvider,
};

#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "monitor settings mirror independent command-line switches"
)]
#[expect(
    clippy::module_name_repetitions,
    reason = "a config type in the `config` module reads better with the `Config` suffix"
)]
pub struct MonitorConfig {
    pub lang: String,
    pub overwrite_policy: OverwritePolicy,
    pub api_poll_interval: u32,
    pub enrich_prompt: bool,
    pub generate_tags: bool,
    pub preserve_human: bool,
    pub disable_ai_wrapper: bool,
    pub thumbnail_size: ThumbnailSize,
}

impl MonitorConfig {
    #[must_use]
    pub fn from_args(args: &Args, lang: &str) -> Self {
        Self {
            lang: lang.to_owned(),
            overwrite_policy: args.effective_overwrite_policy(),
            api_poll_interval: args.api_poll_interval,
            enrich_prompt: args.enrich_prompt,
            generate_tags: args.generate_tags,
            preserve_human: args.preserve_human,
            disable_ai_wrapper: args.disable_ai_wrapper,
            thumbnail_size: args.thumbnail_size,
        }
    }
}

#[derive(Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "processing options mirror independent command-line switches"
)]
pub struct ProcessingContext<'a> {
    pub immich_api_provider: &'a ApiProvider,
    pub prompt: &'a str,
    pub host_manager: &'a HostManager,
    pub overwrite_policy: OverwritePolicy,
    pub enrich_prompt: bool,
    pub preserve_human: bool,
    pub disable_ai_wrapper: bool,
    pub generate_tags: bool,
}

impl<'a> ProcessingContext<'a> {
    #[must_use]
    pub const fn new(
        immich_api_provider: &'a ApiProvider,
        prompt: &'a str,
        host_manager: &'a HostManager,
        overwrite_policy: OverwritePolicy,
        enrich_prompt: bool,
        preserve_human: bool,
        disable_ai_wrapper: bool,
    ) -> Self {
        Self {
            immich_api_provider,
            prompt,
            host_manager,
            overwrite_policy,
            enrich_prompt,
            preserve_human,
            disable_ai_wrapper,
            generate_tags: false,
        }
    }

    #[must_use]
    pub const fn with_generate_tags(mut self, generate_tags: bool) -> Self {
        self.generate_tags = generate_tags;
        self
    }

    #[must_use]
    pub fn output_prompt(&self, prompt: &str) -> String {
        if self.generate_tags {
            format!(
                "{prompt}\n\nReturn exactly one JSON object with two fields: \
                 \"description\" (a detailed plain-text description) and \"tags\" \
                 (an array of concise, relevant tag names). Do not include markdown \
                 fences or any text outside the JSON object."
            )
        } else {
            prompt.to_owned()
        }
    }
}
