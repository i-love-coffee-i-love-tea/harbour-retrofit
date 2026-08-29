/// FIT message type constants and field definitions.
///
/// Hard-coded for the ~10 message types RetroFIT uses.

/// FIT message numbers (global message number constants).
pub mod mesg_num {
    pub const FILE_ID: u16 = 0;
    pub const SESSION: u16 = 18;
    pub const LAP: u16 = 19;
    pub const RECORD: u16 = 20;
    pub const EVENT: u16 = 21;
    pub const COURSE: u16 = 31;
    pub const COURSE_POINT: u16 = 32;
    pub const ACTIVITY: u16 = 34;
    pub const LOCATION: u16 = 29; // Garmin extension, non-standard
    pub const FILE_CREATOR: u16 = 49;
    pub const USER_PROFILE: u16 = 3;
    pub const DEVICE_INFO: u16 = 23;
    pub const SPORT: u16 = 12;
}

/// FIT file type constants.
pub mod file_type {
    pub const ACTIVITY: u8 = 4;
    pub const COURSE: u8 = 6;
    pub const LOCATIONS: u8 = 8;
}

/// FIT manufacturer constants.
pub mod manufacturer {
    pub const GARMIN: u16 = 1;
}

/// FIT sport constants.
pub mod sport {
    pub const GENERIC: u8 = 0;
    pub const RUNNING: u8 = 1;
    pub const CYCLING: u8 = 2;
}

/// FIT event type constants.
pub mod event_type {
    pub const START: u8 = 0;
    pub const STOP: u8 = 1;
}

/// FIT event constants.
pub mod event {
    pub const TIMER: u8 = 0;
}

/// FIT course point type constants.
pub mod course_point_type {
    pub const GENERIC: u8 = 0;
    pub const SUMMIT: u8 = 1;
    pub const VALLEY: u8 = 2;
    pub const WATER: u8 = 3;
    pub const FOOD: u8 = 4;
    pub const DANGER: u8 = 5;
    pub const LEFT: u8 = 6;
    pub const RIGHT: u8 = 7;
    pub const STRAIGHT: u8 = 8;
    pub const FIRST_AID: u8 = 9;
    pub const FOURTH_CATEGORY: u8 = 10;
    pub const THIRD_CATEGORY: u8 = 11;
    pub const SECOND_CATEGORY: u8 = 12;
    pub const FIRST_CATEGORY: u8 = 13;
    pub const HORS_CATEGORY: u8 = 14;
    pub const SPRINT: u8 = 15;
    pub const LEFT_FORK: u8 = 16;
    pub const RIGHT_FORK: u8 = 17;
    pub const MIDDLE_FORK: u8 = 18;
    pub const SLIGHT_LEFT: u8 = 19;
    pub const SHARP_LEFT: u8 = 20;
    pub const SLIGHT_RIGHT: u8 = 21;
    pub const SHARP_RIGHT: u8 = 22;
    pub const U_TURN: u8 = 23;
    pub const SEGMENT_START: u8 = 24;
    pub const SEGMENT_END: u8 = 25;
}

/// FileId field numbers.
pub mod file_id_fields {
    pub const TYPE: u8 = 0;
    pub const MANUFACTURER: u8 = 1;
    pub const PRODUCT: u8 = 2;
    pub const SERIAL_NUMBER: u8 = 3;
    pub const TIME_CREATED: u8 = 4;
    pub const NUMBER: u8 = 5;
}

/// FileCreator field numbers.
pub mod file_creator_fields {
    pub const SOFTWARE_VERSION: u8 = 0;
    pub const HARDWARE_VERSION: u8 = 1;
}

/// Course field numbers.
pub mod course_fields {
    pub const SPORT: u8 = 0;
    pub const NAME: u8 = 5;
}

/// CoursePoint field numbers.
pub mod course_point_fields {
    pub const TIMESTAMP: u8 = 1;
    pub const POSITION_LAT: u8 = 2;
    pub const POSITION_LONG: u8 = 3;
    pub const DISTANCE: u8 = 4;
    pub const TYPE: u8 = 5;
    pub const NAME: u8 = 6;
    pub const MESSAGE_INDEX: u8 = 254;
}

/// Location (proprietary) field numbers.
pub mod location_fields {
    pub const NAME: u8 = 0;
    pub const POSITION_LAT: u8 = 1;
    pub const POSITION_LONG: u8 = 2;
    pub const ALTITUDE: u8 = 3;
    pub const SYMBOL: u8 = 4;
    pub const ACTIVITY_IDENTIFIER: u8 = 5;
    pub const MESSAGE_INDEX: u8 = 254;
    pub const TIMESTAMP: u8 = 253;
}

/// Record field numbers.
pub mod record_fields {
    pub const TIMESTAMP: u8 = 253;
    pub const POSITION_LAT: u8 = 0;
    pub const POSITION_LONG: u8 = 1;
    pub const ALTITUDE: u8 = 2;
    pub const HEART_RATE: u8 = 3;
    pub const CADENCE: u8 = 4;
    pub const DISTANCE: u8 = 5;
    pub const SPEED: u8 = 6;
    pub const TEMPERATURE: u8 = 13;
}

/// Lap field numbers.
pub mod lap_fields {
    pub const TIMESTAMP: u8 = 253;
    pub const START_TIME: u8 = 2;
    pub const START_POSITION_LAT: u8 = 3;
    pub const START_POSITION_LONG: u8 = 4;
    pub const END_POSITION_LAT: u8 = 5;
    pub const END_POSITION_LONG: u8 = 6;
    pub const TOTAL_ELAPSED_TIME: u8 = 7;
    pub const TOTAL_DISTANCE: u8 = 9;
}

/// Event field numbers.
pub mod event_fields {
    pub const TIMESTAMP: u8 = 253;
    pub const EVENT: u8 = 0;
    pub const EVENT_TYPE: u8 = 1;
}

/// UserProfile field numbers.
pub mod user_profile_fields {
    pub const WEIGHT: u8 = 4;        // uint16, 0.01 kg units (100 = 1.00 kg)
    pub const HEIGHT: u8 = 5;        // uint8, 0.01 m units (175 = 1.75 m)
    pub const GENDER: u8 = 1;        // enum: 0=female, 1=male
    pub const AGE: u8 = 6;           // uint8, years
    pub const RESTING_HEART_RATE: u8 = 22; // uint8, bpm
    pub const DEFAULT_MAX_HEART_RATE: u8 = 23; // uint8, bpm
}

/// DeviceInfo field numbers.
pub mod device_info_fields {
    pub const TIMESTAMP: u8 = 253;
    pub const SERIAL_NUMBER: u8 = 0;  // uint32z
    pub const MANUFACTURER: u8 = 1;   // uint16
    pub const PRODUCT: u8 = 2;        // uint16
    pub const SOFTWARE_VERSION: u8 = 5; // uint16 (scale 100)
    pub const HARDWARE_VERSION: u8 = 6; // uint8
    pub const BATTERY_VOLTAGE: u8 = 10; // uint16 (scale 256)
    pub const BATTERY_STATUS: u8 = 11;  // enum
}
