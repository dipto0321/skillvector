CREATE TABLE profiles (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 80),
    years INTEGER NOT NULL CHECK (years BETWEEN 0 AND 80),
    summary TEXT NOT NULL DEFAULT '' CHECK (length(summary) <= 500),
    goal_title TEXT NOT NULL CHECK (length(trim(goal_title)) BETWEEN 1 AND 120),
    goal_type TEXT NOT NULL CHECK (goal_type IN ('project', 'role', 'stack'))
);

CREATE TABLE skills (
    id INTEGER PRIMARY KEY CHECK (id != 0),
    name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK (length(trim(name)) BETWEEN 1 AND 80),
    parent_id INTEGER REFERENCES skills(id) DEFERRABLE INITIALLY DEFERRED,
    CHECK (id > 0 OR parent_id IS NULL)
);

CREATE TABLE memberships (
    profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
    skill_id INTEGER NOT NULL REFERENCES skills(id),
    kind TEXT NOT NULL CHECK (kind IN ('known', 'required')),
    level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 4),
    PRIMARY KEY (profile_id, skill_id, kind)
);

CREATE TABLE dismissals (
    profile_id INTEGER NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
    skill_id INTEGER NOT NULL REFERENCES skills(id),
    PRIMARY KEY (profile_id, skill_id)
);
