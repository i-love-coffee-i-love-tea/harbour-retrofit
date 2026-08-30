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
    pub const POWER: u8 = 7;
    pub const GRADE: u8 = 9;
    pub const CALORIES: u8 = 11;
    pub const TEMPERATURE: u8 = 13;
    pub const ACCUMULATED_POWER: u8 = 29;
    pub const LEFT_RIGHT_BALANCE: u8 = 30;
    pub const GPS_ACCURACY: u8 = 27;
    pub const VERTICAL_SPEED: u8 = 35;
    pub const FRACTIONAL_CADENCE: u8 = 32;
    pub const VERTICAL_OSCILLATION: u8 = 39;
    pub const GROUND_CONTACT_TIME: u8 = 40;
    pub const STRIDE_LENGTH: u8 = 46;
    pub const ENHANCED_SPEED: u8 = 73;
    pub const ENHANCED_ALTITUDE: u8 = 78;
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
    pub const DATA: u8 = 3;
}

/// FIT event type constants.
pub mod event_type {
    pub const TIMER: u8 = 0;
    pub const WORKOUT: u8 = 3;
    pub const WORKOUT_STEP: u8 = 4;
    pub const POWER_DOWN: u8 = 5;
    pub const POWER_UP: u8 = 6;
    pub const OFF_COURSE: u8 = 7;
    pub const SESSION: u8 = 8;
    pub const LAP: u8 = 9;
    pub const COURSE_POINT: u8 = 10;
    pub const BATTERY: u8 = 11;
    pub const VIRTUAL_PARTNER_PACE: u8 = 12;
    pub const HR_HIGH_ALERT: u8 = 13;
    pub const HR_LOW_ALERT: u8 = 14;
    pub const SPEED_HIGH_ALERT: u8 = 15;
    pub const SPEED_LOW_ALERT: u8 = 16;
    pub const CAD_HIGH_ALERT: u8 = 17;
    pub const CAD_LOW_ALERT: u8 = 18;
    pub const POWER_HIGH_ALERT: u8 = 19;
    pub const POWER_LOW_ALERT: u8 = 20;
    pub const RECOVERY_HR: u8 = 21;
    pub const BATTERY_LOW: u8 = 22;
    pub const TIME_DURATION_ALERT: u8 = 23;
    pub const DISTANCE_DURATION_ALERT: u8 = 24;
    pub const CALORIE_DURATION_ALERT: u8 = 25;
    pub const ACTIVITY: u8 = 26;
    pub const FITNESS_EQUIPMENT: u8 = 27;
    pub const LENGTH: u8 = 28;
    pub const USER_MARKER: u8 = 32;
    pub const SPORT_POINT: u8 = 33;
    pub const CALIBRATION: u8 = 36;
    pub const FRONT_GEAR_CHANGE: u8 = 42;
    pub const REAR_GEAR_CHANGE: u8 = 43;
    pub const RIDER_POSITION_CHANGE: u8 = 44;
    pub const ELEV_HIGH_ALERT: u8 = 45;
    pub const ELEV_LOW_ALERT: u8 = 46;
    pub const COMM_TIMEOUT: u8 = 47;
    pub const AUTO_ACTIVITY_DETECT: u8 = 54;
}

/// FIT event action constants.
pub mod event_action {
    pub const START: u8 = 0;
    pub const STOP: u8 = 1;
    pub const MARKER: u8 = 3;
    pub const STOP_ALL: u8 = 4;
}

/// UserProfile field numbers.
pub mod user_profile_fields {
    pub const GENDER: u8 = 1;        // enum: 0=female, 1=male
    pub const AGE: u8 = 2;           // uint8, years
    pub const HEIGHT: u8 = 3;        // uint8, scale 100, units m (169 = 1.69m)
    pub const WEIGHT: u8 = 4;        // uint16, scale 10, units kg (590 = 59.0kg)
    pub const RESTING_HEART_RATE: u8 = 8; // uint8, bpm
    pub const DEFAULT_MAX_HEART_RATE: u8 = 11; // uint8, bpm
    pub const WAKE_TIME: u8 = 28;    // uint32, seconds from midnight
    pub const SLEEP_TIME: u8 = 29;   // uint32, seconds from midnight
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
