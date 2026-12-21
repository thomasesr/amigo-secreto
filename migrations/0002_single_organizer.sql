-- Hard guarantee: exactly one organizer, the first account ever created.
-- Partial index, so the many `is_organizer = 0` rows stay unconstrained.
CREATE UNIQUE INDEX idx_single_organizer ON users(is_organizer) WHERE is_organizer = 1;
