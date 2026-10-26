# Use SQLite and a small storage module

Store project-local boards in SQLite, prioritizing the consistency of committing each operation's changes atomically over Git-readable storage diffs. Keep SQL and storage complexity within a small storage module, without introducing an ORM or a generic Repository layer. This carries forward a decision from the legacy product plan; it does not mean the decision has been implemented or verified in the rebuild.
