diesel::table! {
    servers (id) {
        id -> Integer,
        ip_address -> Text,
        tag -> Nullable<Text>,
        group -> Nullable<Text>,
        env -> Nullable<Text>,
        is_active -> Nullable<Integer>,
        notes -> Nullable<Text>,
        service_port -> Nullable<Integer>,
        created_at -> Nullable<Text>,
        updated_at -> Nullable<Text>,
        deleted_at -> Nullable<Text>,
    }
}