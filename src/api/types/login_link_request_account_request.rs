pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct LoginLinkRequestAccountRequest {
    #[serde(default)]
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locale: Option<LoginLinkRequestAccountRequestLocale>,
    #[serde(rename = "acceptTerms")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_terms: Option<bool>,
    #[serde(rename = "acceptDpa")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accept_dpa: Option<bool>,
    #[serde(rename = "referralCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referral_code: Option<String>,
    #[serde(rename = "promoCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promo_code: Option<String>,
    #[serde(rename = "utmSource")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub utm_source: Option<String>,
    #[serde(rename = "utmMedium")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub utm_medium: Option<String>,
    #[serde(rename = "utmCampaign")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub utm_campaign: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<LoginLinkRequestAccountRequestApp>,
}

impl LoginLinkRequestAccountRequest {
    pub fn builder() -> LoginLinkRequestAccountRequestBuilder {
        <LoginLinkRequestAccountRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LoginLinkRequestAccountRequestBuilder {
    email: Option<String>,
    locale: Option<LoginLinkRequestAccountRequestLocale>,
    accept_terms: Option<bool>,
    accept_dpa: Option<bool>,
    referral_code: Option<String>,
    promo_code: Option<String>,
    utm_source: Option<String>,
    utm_medium: Option<String>,
    utm_campaign: Option<String>,
    app: Option<LoginLinkRequestAccountRequestApp>,
}

impl LoginLinkRequestAccountRequestBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn locale(mut self, value: LoginLinkRequestAccountRequestLocale) -> Self {
        self.locale = Some(value);
        self
    }

    pub fn accept_terms(mut self, value: bool) -> Self {
        self.accept_terms = Some(value);
        self
    }

    pub fn accept_dpa(mut self, value: bool) -> Self {
        self.accept_dpa = Some(value);
        self
    }

    pub fn referral_code(mut self, value: impl Into<String>) -> Self {
        self.referral_code = Some(value.into());
        self
    }

    pub fn promo_code(mut self, value: impl Into<String>) -> Self {
        self.promo_code = Some(value.into());
        self
    }

    pub fn utm_source(mut self, value: impl Into<String>) -> Self {
        self.utm_source = Some(value.into());
        self
    }

    pub fn utm_medium(mut self, value: impl Into<String>) -> Self {
        self.utm_medium = Some(value.into());
        self
    }

    pub fn utm_campaign(mut self, value: impl Into<String>) -> Self {
        self.utm_campaign = Some(value.into());
        self
    }

    pub fn app(mut self, value: LoginLinkRequestAccountRequestApp) -> Self {
        self.app = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LoginLinkRequestAccountRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](LoginLinkRequestAccountRequestBuilder::email)
    pub fn build(self) -> Result<LoginLinkRequestAccountRequest, BuildError> {
        Ok(LoginLinkRequestAccountRequest {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            locale: self.locale,
            accept_terms: self.accept_terms,
            accept_dpa: self.accept_dpa,
            referral_code: self.referral_code,
            promo_code: self.promo_code,
            utm_source: self.utm_source,
            utm_medium: self.utm_medium,
            utm_campaign: self.utm_campaign,
            app: self.app,
        })
    }
}
