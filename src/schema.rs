diesel::table! {
    access_caps (id) {
        #[max_length = 66]
        id -> Varchar,
        version -> Int8,
        #[max_length = 66]
        entity_id -> Varchar,
        transferable -> Bool,
        #[max_length = 66]
        owner_address -> Varchar,
        owner_kind -> Text,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    address_aliases (address, alias) {
        #[max_length = 66]
        address -> Varchar,
        #[max_length = 66]
        alias -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    admin_acl_entries (table_id, address) {
        #[max_length = 66]
        table_id -> Varchar,
        #[max_length = 66]
        acl_id -> Varchar,
        role -> Text,
        #[max_length = 66]
        address -> Varchar,
        #[max_length = 66]
        entry_object_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    character_identities (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        version -> Int8,
        name -> Nullable<Text>,
        #[max_length = 20]
        tribe_id -> Varchar,
        #[max_length = 66]
        owner_address -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    creation_layout_modules (table_id, module_id) {
        #[max_length = 66]
        table_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        module_id -> Numeric,
        section_id -> Numeric,
        #[max_length = 66]
        entry_object_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    creation_layout_sections (table_id, section_id) {
        #[max_length = 66]
        table_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        section_id -> Numeric,
        module_ids -> Array<Numeric>,
        #[max_length = 66]
        entry_object_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    creation_layouts (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        version -> Int8,
        section_ids -> Array<Numeric>,
        #[max_length = 66]
        sections_table_id -> Varchar,
        #[max_length = 66]
        module_to_section_table_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    entities (id) {
        #[max_length = 66]
        id -> Varchar,
        version -> Int8,
        #[max_length = 20]
        item_id -> Varchar,
        tenant -> Text,
        #[max_length = 66]
        access_cap_id -> Nullable<Varchar>,
        component_ids -> Array<Numeric>,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    entity_action_requirements (entity_id, scope, action_name, requirement_index) {
        #[max_length = 66]
        entity_id -> Varchar,
        scope -> Text,
        action_name -> Text,
        requirement_index -> Int4,
        type_name -> Text,
        #[max_length = 66]
        package_id -> Varchar,
        module_name -> Text,
        struct_name -> Text,
        component_id -> Nullable<Numeric>,
        data -> Text,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    entity_actions (entity_id, scope, name) {
        #[max_length = 66]
        entity_id -> Varchar,
        scope -> Text,
        name -> Text,
        version -> Int8,
        #[max_length = 66]
        df_object_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    entity_dockings (entity_id, docked_entity_id) {
        #[max_length = 66]
        entity_id -> Varchar,
        #[max_length = 66]
        docked_entity_id -> Varchar,
        #[max_length = 66]
        df_object_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    entity_metadata (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        version -> Int8,
        name -> Text,
        description -> Text,
        url -> Text,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    entity_policies (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        version -> Int8,
        open -> Bool,
        status -> Text,
        #[max_length = 66]
        manifest_id -> Nullable<Varchar>,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    entity_policy_rules (policy_id, permission, action, requirement_index) {
        #[max_length = 66]
        policy_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        permission -> Text,
        action -> Text,
        requirement_index -> Int4,
        type_name -> Text,
        #[max_length = 66]
        package_id -> Varchar,
        module_name -> Text,
        struct_name -> Text,
        component_id -> Nullable<Numeric>,
        data -> Text,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    eve_coin_flows (flow_id, occurred_at) {
        #[max_length = 100]
        flow_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        tx_digest -> Varchar,
        #[max_length = 66]
        sender -> Varchar,
        #[max_length = 66]
        owner_address -> Varchar,
        owner_kind -> Text,
        amount_in -> Numeric,
        amount_out -> Numeric,
        net_delta -> Numeric,
        checkpoint -> Int8,
    }
}

diesel::table! {
    eve_coins (id) {
        #[max_length = 66]
        id -> Varchar,
        balance -> Numeric,
        #[max_length = 66]
        owner_address -> Varchar,
        owner_kind -> Text,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    eve_currency (id) {
        #[max_length = 66]
        id -> Varchar,
        decimals -> Int2,
        name -> Text,
        symbol -> Text,
        description -> Text,
        icon_url -> Text,
        total_supply -> Nullable<Numeric>,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    eve_treasury (id) {
        #[max_length = 66]
        id -> Varchar,
        balance -> Numeric,
        #[max_length = 66]
        owner_address -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    events_access_cap_created (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        cap_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
    }
}

diesel::table! {
    events_access_cap_destroyed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        cap_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
    }
}

diesel::table! {
    events_access_manifest_attached (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        #[max_length = 66]
        manifest_id -> Varchar,
    }
}

diesel::table! {
    events_access_manifest_detached (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
    }
}

diesel::table! {
    events_access_open_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        open -> Bool,
    }
}

diesel::table! {
    events_access_rule_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        permission -> Text,
        action -> Nullable<Text>,
        is_set -> Bool,
    }
}

diesel::table! {
    events_access_status_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        status -> Text,
    }
}

diesel::table! {
    events_character_created (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        character_id -> Varchar,
        #[max_length = 20]
        item_id -> Varchar,
        tenant -> Text,
        #[max_length = 20]
        tribe_id -> Varchar,
        #[max_length = 66]
        owner_address -> Varchar,
    }
}

diesel::table! {
    events_character_updated (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        character_id -> Varchar,
        #[max_length = 20]
        item_id -> Varchar,
        tenant -> Text,
        #[max_length = 20]
        tribe_id -> Varchar,
    }
}

diesel::table! {
    events_entity_created (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        #[max_length = 20]
        item_id -> Varchar,
        tenant -> Text,
    }
}

diesel::table! {
    events_entity_deleted (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        #[max_length = 20]
        item_id -> Varchar,
        tenant -> Text,
    }
}

diesel::table! {
    events_entity_docked (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        target_id -> Varchar,
        #[max_length = 66]
        chaser_id -> Varchar,
    }
}

diesel::table! {
    events_entity_undocked (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        target_id -> Varchar,
        #[max_length = 66]
        chaser_id -> Varchar,
    }
}

diesel::table! {
    events_fuel_added (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
        fuel_type -> Int8,
        amount -> Int8,
        resulting_amount -> Int8,
        resulting_impulse -> Int8,
        resulting_containment_burden -> Int8,
        resulting_volatility -> Int8,
        resulting_thermal_inefficiency -> Int8,
        resulting_unit_volume -> Int8,
    }
}

diesel::table! {
    events_fuel_bay_attached (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
        capacity -> Int8,
        containment_rating -> Int8,
    }
}

diesel::table! {
    events_fuel_bay_detached (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
    }
}

diesel::table! {
    events_fuel_bay_installed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
    }
}

diesel::table! {
    events_fuel_bay_toggled (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
        online -> Bool,
    }
}

diesel::table! {
    events_fuel_bay_uninstalled (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
    }
}

diesel::table! {
    events_fuel_item_deposited (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        item_id -> Varchar,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
    }
}

diesel::table! {
    events_fuel_load_destroyed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
        fuel_type -> Nullable<Int8>,
        quantity -> Int8,
        impulse -> Int8,
        containment_burden -> Int8,
        volatility -> Int8,
        thermal_inefficiency -> Int8,
        unit_volume -> Int8,
    }
}

diesel::table! {
    events_fuel_siphoned (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        tenant -> Text,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
        fuel_type -> Int8,
        quantity -> Int8,
        impulse -> Int8,
        volatility -> Int8,
        containment_burden -> Int8,
        thermal_inefficiency -> Int8,
        unit_volume -> Int8,
    }
}

diesel::table! {
    events_fuel_withdrawn (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_type -> Int8,
        fuel_bay_id -> Nullable<Numeric>,
        quantity -> Int8,
        remaining -> Int8,
    }
}

diesel::table! {
    events_generator_connected (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        generator_id -> Numeric,
        fuel_type -> Int8,
        selectable_fuel_types -> Array<Int8>,
        max_output_mw -> Int8,
        impulse_limit -> Int8,
        volatility_limit -> Int8,
    }
}

diesel::table! {
    events_generator_disconnected (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        generator_id -> Numeric,
    }
}

diesel::table! {
    events_generator_fuel_type_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        generator_id -> Numeric,
        fuel_type -> Int8,
    }
}

diesel::table! {
    events_generator_installed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
    }
}

diesel::table! {
    events_generator_output_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        #[max_length = 20]
        item_id -> Varchar,
        tenant -> Text,
        generator_id -> Numeric,
        max_output_mw -> Int8,
    }
}

diesel::table! {
    events_generator_toggled (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        generator_id -> Numeric,
        online -> Bool,
    }
}

diesel::table! {
    events_generator_uninstalled (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
    }
}

diesel::table! {
    events_inventory_installed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        inventory_type_id -> Int8,
        name -> Nullable<Text>,
        capacity -> Int8,
    }
}

diesel::table! {
    events_inventory_migrated (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        from_entity_id -> Varchar,
        #[max_length = 66]
        to_entity_id -> Varchar,
        component_id -> Numeric,
        inventory_type_id -> Int8,
        capacity -> Int8,
        used -> Int8,
    }
}

diesel::table! {
    events_inventory_uninstalled (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        used_before -> Int8,
        balance_count -> Int8,
        batch_count -> Int8,
    }
}

diesel::table! {
    events_item_burned (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        balance_after -> Int8,
        used_after -> Int8,
    }
}

diesel::table! {
    events_item_deposited (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        #[max_length = 66]
        transit_id -> Varchar,
        balance_after -> Int8,
        used_after -> Int8,
    }
}

diesel::table! {
    events_item_minted (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        balance_after -> Int8,
        used_after -> Int8,
    }
}

diesel::table! {
    events_item_withdrawn (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        #[max_length = 66]
        transit_id -> Varchar,
        balance_after -> Int8,
        used_after -> Int8,
    }
}

diesel::table! {
    events_items_deposited (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        batch_index -> Int8,
        batch_count -> Int8,
        item_index -> Int4,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        #[max_length = 66]
        transit_id -> Varchar,
        balance_after -> Int8,
        used_after -> Int8,
    }
}

diesel::table! {
    events_items_destroyed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        batch_index -> Int8,
        item_index -> Int4,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        volume -> Int8,
    }
}

diesel::table! {
    events_items_withdrawn (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        batch_index -> Int8,
        batch_count -> Int8,
        item_index -> Int4,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        #[max_length = 66]
        transit_id -> Varchar,
        balance_after -> Int8,
        used_after -> Int8,
    }
}

diesel::table! {
    events_layout_module_added (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        section_id -> Numeric,
        module_id -> Numeric,
    }
}

diesel::table! {
    events_layout_module_removed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        section_id -> Numeric,
        module_id -> Numeric,
    }
}

diesel::table! {
    events_layout_module_section_migrated (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        from_section_id -> Numeric,
        to_section_id -> Numeric,
        module_id -> Numeric,
    }
}

diesel::table! {
    events_layout_section_added (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        section_id -> Numeric,
        module_ids -> Array<Numeric>,
    }
}

diesel::table! {
    events_layout_section_removed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        section_id -> Numeric,
    }
}

diesel::table! {
    events_layout_uninstalled (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
    }
}

diesel::table! {
    events_manifest_characters_added (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        manifest_id -> Varchar,
        characters -> Array<Text>,
    }
}

diesel::table! {
    events_manifest_characters_removed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        manifest_id -> Varchar,
        characters -> Array<Text>,
        roster_version -> Int8,
    }
}

diesel::table! {
    events_manifest_created (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        manifest_id -> Varchar,
        #[max_length = 66]
        cap_id -> Varchar,
        name -> Text,
    }
}

diesel::table! {
    events_manifest_deleted (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        manifest_id -> Varchar,
    }
}

diesel::table! {
    events_manifest_renamed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        manifest_id -> Varchar,
        name -> Text,
    }
}

diesel::table! {
    events_metadata_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        #[max_length = 20]
        item_id -> Varchar,
        tenant -> Text,
        name -> Text,
        description -> Text,
        url -> Text,
    }
}

diesel::table! {
    events_module_connected (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        module_id -> Numeric,
        line_loss -> Int8,
        priority -> Int8,
    }
}

diesel::table! {
    events_module_desired_state_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        module_id -> Numeric,
        online -> Bool,
    }
}

diesel::table! {
    events_module_disconnected (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        module_id -> Numeric,
    }
}

diesel::table! {
    events_module_power_spec_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        #[max_length = 20]
        item_id -> Varchar,
        tenant -> Text,
        module_id -> Numeric,
        power_req -> Int8,
        draw_kind -> Text,
    }
}

diesel::table! {
    events_module_priority_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        module_id -> Numeric,
        priority -> Int8,
    }
}

diesel::table! {
    events_power_draw_changed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        module_id -> Numeric,
        active_draw -> Int8,
    }
}

diesel::table! {
    events_power_grid_installed (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
    }
}

diesel::table! {
    events_power_grid_uninstalled (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
    }
}

diesel::table! {
    events_power_toggled (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        entity_id -> Varchar,
        is_on -> Bool,
    }
}

diesel::table! {
    events_variant_registered (event_id, occurred_at) {
        #[max_length = 100]
        event_id -> Varchar,
        occurred_at -> Timestamptz,
        #[max_length = 66]
        variant_object_id -> Varchar,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity_kind -> Text,
    }
}

diesel::table! {
    fuel_bays (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        version -> Int8,
        name -> Nullable<Text>,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    generators (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        version -> Int8,
        name -> Nullable<Text>,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    generic_modules (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        version -> Int8,
        name -> Nullable<Text>,
        type_id -> Int8,
        data -> Text,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    inventories (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        version -> Int8,
        name -> Nullable<Text>,
        type_id -> Int8,
        capacity -> Int8,
        used -> Int8,
        #[max_length = 66]
        balances_table_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    inventory_balances (table_id, tenant, type_id, variant_id) {
        #[max_length = 66]
        table_id -> Varchar,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        quantity -> Int8,
        unit_volume -> Int8,
        decimals -> Int2,
        #[max_length = 66]
        entry_object_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    killmails (id, occurred_at) {
        #[max_length = 66]
        id -> Varchar,
        version -> Int8,
        #[max_length = 20]
        kill_id -> Varchar,
        tenant -> Text,
        occurred_at -> Timestamptz,
        #[max_length = 20]
        solar_system_id -> Varchar,
        loss_type -> Text,
        #[max_length = 20]
        killer_id -> Varchar,
        #[max_length = 20]
        victim_id -> Varchar,
        #[max_length = 20]
        reporter_id -> Varchar,
    }
}

diesel::table! {
    manifest_caps (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        manifest_id -> Varchar,
        #[max_length = 66]
        owner_address -> Varchar,
        owner_kind -> Text,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    manifest_characters (table_id, character_id) {
        #[max_length = 66]
        table_id -> Varchar,
        #[max_length = 66]
        manifest_id -> Varchar,
        #[max_length = 66]
        character_id -> Varchar,
        #[max_length = 66]
        entry_object_id -> Varchar,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    manifests (id) {
        #[max_length = 66]
        id -> Varchar,
        version -> Int8,
        #[max_length = 66]
        cap_id -> Varchar,
        name -> Text,
        #[max_length = 66]
        characters_table_id -> Varchar,
        roster_version -> Int8,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    power_grid_fuel_bays (grid_id, fuel_bay_id) {
        #[max_length = 66]
        grid_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
        capacity -> Int8,
        containment_rating -> Int8,
        online -> Bool,
        fuel_type -> Nullable<Int8>,
        fuel_quantity -> Int8,
        fuel_impulse -> Int8,
        fuel_containment_burden -> Int8,
        fuel_volatility -> Int8,
        fuel_thermal_inefficiency -> Int8,
        fuel_unit_volume -> Int8,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    power_grid_generators (grid_id, generator_id) {
        #[max_length = 66]
        grid_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        generator_id -> Numeric,
        fuel_type -> Int8,
        selectable_fuel_types -> Array<Int8>,
        max_output_mw -> Int8,
        impulse_limit -> Int8,
        volatility_limit -> Int8,
        online -> Bool,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    power_grid_modules (grid_id, module_id) {
        #[max_length = 66]
        grid_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        module_id -> Numeric,
        power_req -> Int8,
        draw_kind -> Text,
        priority -> Int8,
        line_loss -> Int8,
        desired_online -> Bool,
        active_draw_at_last_settled -> Int8,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    power_grid_stashed_fuels (grid_id, fuel_bay_id) {
        #[max_length = 66]
        grid_id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        fuel_bay_id -> Numeric,
        fuel_type -> Nullable<Int8>,
        quantity -> Int8,
        impulse -> Int8,
        containment_burden -> Int8,
        volatility -> Int8,
        thermal_inefficiency -> Int8,
        unit_volume -> Int8,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    power_grids (id) {
        #[max_length = 66]
        id -> Varchar,
        #[max_length = 66]
        entity_id -> Varchar,
        component_id -> Numeric,
        version -> Int8,
        on_at_last_settled -> Bool,
        last_settled_ms -> Int8,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    system_table_registry (table_id) {
        #[max_length = 66]
        table_id -> Varchar,
        #[max_length = 66]
        parent_id -> Varchar,
        #[max_length = 66]
        package_id -> Varchar,
        module_name -> Text,
        struct_name -> Text,
        field_name -> Text,
        key_type -> Text,
        value_type -> Text,
        checkpoint_updated -> Int8,
    }
}

diesel::table! {
    variant_properties (variant_object_id, property_id) {
        #[max_length = 66]
        variant_object_id -> Varchar,
        property_id -> Int4,
        magnitude -> Numeric,
        negative -> Bool,
    }
}

diesel::table! {
    variants (id) {
        #[max_length = 66]
        id -> Varchar,
        tenant -> Text,
        type_id -> Int8,
        variant_id -> Numeric,
        decimals -> Int2,
        quantity_kind -> Text,
        unit_volume -> Int8,
    }
}

diesel::allow_tables_to_appear_in_same_query!(
    access_caps,
    address_aliases,
    admin_acl_entries,
    character_identities,
    creation_layout_modules,
    creation_layout_sections,
    creation_layouts,
    entities,
    entity_action_requirements,
    entity_actions,
    entity_dockings,
    entity_metadata,
    entity_policies,
    entity_policy_rules,
    eve_coin_flows,
    eve_coins,
    eve_currency,
    eve_treasury,
    events_access_cap_created,
    events_access_cap_destroyed,
    events_access_manifest_attached,
    events_access_manifest_detached,
    events_access_open_changed,
    events_access_rule_changed,
    events_access_status_changed,
    events_character_created,
    events_character_updated,
    events_entity_created,
    events_entity_deleted,
    events_entity_docked,
    events_entity_undocked,
    events_fuel_added,
    events_fuel_bay_attached,
    events_fuel_bay_detached,
    events_fuel_bay_installed,
    events_fuel_bay_toggled,
    events_fuel_bay_uninstalled,
    events_fuel_item_deposited,
    events_fuel_load_destroyed,
    events_fuel_siphoned,
    events_fuel_withdrawn,
    events_generator_connected,
    events_generator_disconnected,
    events_generator_fuel_type_changed,
    events_generator_installed,
    events_generator_output_changed,
    events_generator_toggled,
    events_generator_uninstalled,
    events_inventory_installed,
    events_inventory_migrated,
    events_inventory_uninstalled,
    events_item_burned,
    events_item_deposited,
    events_item_minted,
    events_item_withdrawn,
    events_items_deposited,
    events_items_destroyed,
    events_items_withdrawn,
    events_layout_module_added,
    events_layout_module_removed,
    events_layout_module_section_migrated,
    events_layout_section_added,
    events_layout_section_removed,
    events_layout_uninstalled,
    events_manifest_characters_added,
    events_manifest_characters_removed,
    events_manifest_created,
    events_manifest_deleted,
    events_manifest_renamed,
    events_metadata_changed,
    events_module_connected,
    events_module_desired_state_changed,
    events_module_disconnected,
    events_module_power_spec_changed,
    events_module_priority_changed,
    events_power_draw_changed,
    events_power_grid_installed,
    events_power_grid_uninstalled,
    events_power_toggled,
    events_variant_registered,
    fuel_bays,
    generators,
    generic_modules,
    inventories,
    inventory_balances,
    killmails,
    manifest_caps,
    manifest_characters,
    manifests,
    power_grid_fuel_bays,
    power_grid_generators,
    power_grid_modules,
    power_grid_stashed_fuels,
    power_grids,
    system_table_registry,
    variant_properties,
    variants,
);
