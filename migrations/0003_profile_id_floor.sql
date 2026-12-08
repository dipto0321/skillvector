-- A deleted workspace URL must never identify another learner.
CREATE TABLE profile_id_floor (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    retired_through INTEGER NOT NULL
);
INSERT INTO profile_id_floor VALUES (1, 0);
CREATE TRIGGER retire_profile_id AFTER DELETE ON profiles
BEGIN
    UPDATE profile_id_floor SET retired_through = max(retired_through, OLD.id);
END;
