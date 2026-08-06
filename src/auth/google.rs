use google_oauth::AsyncClient;

pub struct GoogleTokenVerifier {
    client: AsyncClient,
}

impl GoogleTokenVerifier {
    pub fn new(client_id: &str) -> Self {
        Self {
            client: AsyncClient::new(client_id),
        }
    }

    pub async fn verify(&self, id_token: &str) -> Result<GoogleIdTokenClaims, String> {
        let payload = self.client
            .validate_id_token(id_token)
            .await
            .map_err(|e| e.to_string())?;

        Ok(GoogleIdTokenClaims {
            sub: payload.sub,
            email: payload.email.unwrap_or_default(),
            name: payload.name,
        })
    }
}

pub struct GoogleIdTokenClaims {
    pub sub: String,
    pub email: String,
    pub name: Option<String>,
}