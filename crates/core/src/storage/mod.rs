pub mod adapter;
pub mod schema;

use adapter::{SecureStorageAdapter, StorageError};
use schema::{
    card_field_mappings, login_field_mappings, options_field_mapping, parse_bool_flag,
    serialize_bool_flag, station_field_mapping, telegram_field_mappings, CardSettings,
    FieldMapping, LoginCredentials, RailProvider, ReservationOption, ReservationOptions,
    StationSettings, TelegramSettings,
};

pub struct SecureSettingsStore<A: SecureStorageAdapter> {
    adapter: A,
}

impl<A: SecureStorageAdapter> SecureSettingsStore<A> {
    pub fn new(adapter: A) -> Self {
        Self { adapter }
    }

    pub fn adapter(&self) -> &A {
        &self.adapter
    }

    pub fn adapter_mut(&mut self) -> &mut A {
        &mut self.adapter
    }

    pub fn into_inner(self) -> A {
        self.adapter
    }

    pub fn save_login_credentials(
        &mut self,
        rail: RailProvider,
        credentials: &LoginCredentials,
    ) -> Result<(), StorageError> {
        let [user_id, password, login_ok] = login_field_mappings(rail);

        self.write_mapping(&user_id, &credentials.user_id)?;
        self.write_mapping(&password, &credentials.password)?;
        self.write_mapping(&login_ok, serialize_bool_flag(credentials.login_ok))?;

        Ok(())
    }

    pub fn load_login_credentials(
        &mut self,
        rail: RailProvider,
    ) -> Result<Option<LoginCredentials>, StorageError> {
        let [user_id, password, login_ok] = login_field_mappings(rail);

        let user_id = self.read_with_migration(&user_id)?;
        let password = self.read_with_migration(&password)?;
        let login_ok = self.read_with_migration(&login_ok)?;

        if user_id.is_none() && password.is_none() && login_ok.is_none() {
            return Ok(None);
        }

        Ok(Some(LoginCredentials {
            user_id: user_id.unwrap_or_default(),
            password: password.unwrap_or_default(),
            login_ok: parse_bool_flag(login_ok),
        }))
    }

    pub fn save_card_settings(&mut self, card: &CardSettings) -> Result<(), StorageError> {
        let [number, password, birthday, expire, card_ok] = card_field_mappings();

        self.write_mapping(&number, &card.number)?;
        self.write_mapping(&password, &card.password)?;
        self.write_mapping(&birthday, &card.birthday)?;
        self.write_mapping(&expire, &card.expire)?;
        self.write_mapping(&card_ok, serialize_bool_flag(card.card_ok))?;

        Ok(())
    }

    pub fn load_card_settings(&mut self) -> Result<Option<CardSettings>, StorageError> {
        let [number, password, birthday, expire, card_ok] = card_field_mappings();

        let number = self.read_with_migration(&number)?;
        let password = self.read_with_migration(&password)?;
        let birthday = self.read_with_migration(&birthday)?;
        let expire = self.read_with_migration(&expire)?;
        let card_ok = self.read_with_migration(&card_ok)?;

        if number.is_none()
            && password.is_none()
            && birthday.is_none()
            && expire.is_none()
            && card_ok.is_none()
        {
            return Ok(None);
        }

        Ok(Some(CardSettings {
            number: number.unwrap_or_default(),
            password: password.unwrap_or_default(),
            birthday: birthday.unwrap_or_default(),
            expire: expire.unwrap_or_default(),
            card_ok: parse_bool_flag(card_ok),
        }))
    }

    pub fn save_station_settings(
        &mut self,
        rail: RailProvider,
        station: &StationSettings,
    ) -> Result<(), StorageError> {
        let mapping = station_field_mapping(rail);
        self.write_mapping(&mapping, &station.stations.join(","))
    }

    pub fn load_station_settings(
        &mut self,
        rail: RailProvider,
    ) -> Result<Option<StationSettings>, StorageError> {
        let mapping = station_field_mapping(rail);
        let value = self.read_with_migration(&mapping)?;

        match value {
            Some(serialized) => {
                let stations = serialized
                    .split(',')
                    .filter_map(|entry| {
                        let trimmed = entry.trim();
                        if trimmed.is_empty() {
                            None
                        } else {
                            Some(trimmed.to_string())
                        }
                    })
                    .collect();
                Ok(Some(StationSettings { stations }))
            }
            None => Ok(None),
        }
    }

    pub fn save_reservation_options(
        &mut self,
        options: &ReservationOptions,
    ) -> Result<(), StorageError> {
        let mapping = options_field_mapping();
        let serialized = options
            .options
            .iter()
            .map(ReservationOption::as_legacy_token)
            .collect::<Vec<_>>()
            .join(",");

        self.write_mapping(&mapping, &serialized)
    }

    pub fn load_reservation_options(&mut self) -> Result<Option<ReservationOptions>, StorageError> {
        let mapping = options_field_mapping();
        let value = self.read_with_migration(&mapping)?;

        match value {
            Some(serialized) => {
                let options = serialized
                    .split(',')
                    .filter_map(ReservationOption::from_legacy_token)
                    .collect();
                Ok(Some(ReservationOptions { options }))
            }
            None => Ok(None),
        }
    }

    pub fn save_telegram_settings(
        &mut self,
        telegram: &TelegramSettings,
    ) -> Result<(), StorageError> {
        let [token, chat_id, telegram_ok] = telegram_field_mappings();

        self.write_mapping(&token, &telegram.token)?;
        self.write_mapping(&chat_id, &telegram.chat_id)?;
        self.write_mapping(&telegram_ok, serialize_bool_flag(telegram.telegram_ok))?;

        Ok(())
    }

    pub fn load_telegram_settings(&mut self) -> Result<Option<TelegramSettings>, StorageError> {
        let [token, chat_id, telegram_ok] = telegram_field_mappings();

        let token = self.read_with_migration(&token)?;
        let chat_id = self.read_with_migration(&chat_id)?;
        let telegram_ok = self.read_with_migration(&telegram_ok)?;

        if token.is_none() && chat_id.is_none() && telegram_ok.is_none() {
            return Ok(None);
        }

        Ok(Some(TelegramSettings {
            token: token.unwrap_or_default(),
            chat_id: chat_id.unwrap_or_default(),
            telegram_ok: parse_bool_flag(telegram_ok),
        }))
    }

    fn write_mapping(&mut self, mapping: &FieldMapping, value: &str) -> Result<(), StorageError> {
        self.adapter
            .write_secret(&mapping.canonical.namespace, &mapping.canonical.key, value)
    }

    fn read_with_migration(
        &mut self,
        mapping: &FieldMapping,
    ) -> Result<Option<String>, StorageError> {
        if let Some(value) = self
            .adapter
            .read_secret(&mapping.canonical.namespace, &mapping.canonical.key)?
        {
            return Ok(Some(value));
        }

        for legacy in &mapping.legacy {
            if let Some(value) = self.adapter.read_secret(&legacy.namespace, &legacy.key)? {
                self.adapter.write_secret(
                    &mapping.canonical.namespace,
                    &mapping.canonical.key,
                    &value,
                )?;
                return Ok(Some(value));
            }
        }

        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::adapter::MemorySecureStorage;
    use super::schema::{mask_secret, CardSettings, RailProvider, ReservationOption};
    use super::{
        LoginCredentials, ReservationOptions, SecureSettingsStore, StationSettings,
        TelegramSettings,
    };

    #[test]
    fn secure_store_card_roundtrip() {
        let mut store = SecureSettingsStore::new(MemorySecureStorage::default());
        let expected = CardSettings {
            number: "4111111111111111".to_string(),
            password: "12".to_string(),
            birthday: "900101".to_string(),
            expire: "2807".to_string(),
            card_ok: true,
        };

        store
            .save_card_settings(&expected)
            .expect("card values should be persisted through secure adapter");

        let loaded = store
            .load_card_settings()
            .expect("card values should load through secure adapter")
            .expect("card settings should exist after write");

        assert_eq!(loaded, expected, "card fields should round-trip exactly");

        let masked_log = format!("{:?}", loaded);
        println!("masked card snapshot: {masked_log}");
        assert!(
            masked_log.contains("<redacted>"),
            "sensitive values must be redacted in logs"
        );
        for secret in ["4111111111111111", "12", "900101", "2807"] {
            assert!(
                !masked_log.contains(secret),
                "card secret should not leak in test output"
            );
        }
    }

    #[test]
    fn secure_store_legacy_key_migration() {
        let mut memory = MemorySecureStorage::default();
        memory.seed("card", "number", "5555444433332222");
        memory.seed("card", "password", "33");
        memory.seed("card", "birthday", "850101");
        memory.seed("card", "expire", "2912");
        memory.seed("card", "ok", "1");

        let mut store = SecureSettingsStore::new(memory);
        let loaded = store
            .load_card_settings()
            .expect("legacy card keys should be readable")
            .expect("legacy card keys should hydrate typed card settings");

        assert_eq!(loaded.number, "5555444433332222");
        assert_eq!(loaded.password, "33");
        assert_eq!(loaded.birthday, "850101");
        assert_eq!(loaded.expire, "2912");
        assert!(loaded.card_ok);

        let backend = store.adapter();
        assert_eq!(
            backend.read_raw("secure/card", "number"),
            Some("5555444433332222"),
            "legacy value should be migrated into canonical secure namespace"
        );
    }

    #[test]
    fn secure_store_settings_roundtrip() {
        let mut store = SecureSettingsStore::new(MemorySecureStorage::default());

        let login = LoginCredentials {
            user_id: "sample-user".to_string(),
            password: "sample-pass".to_string(),
            login_ok: true,
        };
        let station = StationSettings {
            stations: vec!["수서".to_string(), "동대구".to_string()],
        };
        let options = ReservationOptions {
            options: vec![
                ReservationOption::Child,
                ReservationOption::Disability1To3,
                ReservationOption::KtxOnly,
            ],
        };
        let telegram = TelegramSettings {
            token: "bot_token_value".to_string(),
            chat_id: "chat-room".to_string(),
            telegram_ok: true,
        };

        store
            .save_login_credentials(RailProvider::Srt, &login)
            .expect("login should persist");
        store
            .save_station_settings(RailProvider::Srt, &station)
            .expect("station selection should persist");
        store
            .save_reservation_options(&options)
            .expect("reservation options should persist");
        store
            .save_telegram_settings(&telegram)
            .expect("telegram settings should persist");

        assert_eq!(
            store
                .load_login_credentials(RailProvider::Srt)
                .expect("login read should succeed")
                .expect("login value should be present"),
            login
        );
        assert_eq!(
            store
                .load_station_settings(RailProvider::Srt)
                .expect("station read should succeed")
                .expect("station value should be present"),
            station
        );
        assert_eq!(
            store
                .load_reservation_options()
                .expect("options read should succeed")
                .expect("options value should be present"),
            options
        );
        assert_eq!(
            store
                .load_telegram_settings()
                .expect("telegram read should succeed")
                .expect("telegram value should be present"),
            telegram
        );
    }

    #[test]
    fn sensitive_debug_output_is_always_redacted() {
        let login_debug = format!(
            "{:?}",
            LoginCredentials {
                user_id: "id-value".to_string(),
                password: "pass-value".to_string(),
                login_ok: true,
            }
        );
        let telegram_debug = format!(
            "{:?}",
            TelegramSettings {
                token: "tg-token".to_string(),
                chat_id: "chat-id".to_string(),
                telegram_ok: true,
            }
        );

        assert!(login_debug.contains(mask_secret("id-value")));
        assert!(telegram_debug.contains(mask_secret("tg-token")));
        for secret in ["id-value", "pass-value", "tg-token", "chat-id"] {
            assert!(!login_debug.contains(secret));
            assert!(!telegram_debug.contains(secret));
        }
    }
}
