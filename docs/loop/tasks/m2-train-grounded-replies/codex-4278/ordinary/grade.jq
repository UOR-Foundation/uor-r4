include "score";
INDEX($codec[0].model.vocab|to_entries[]; .value|tostring)|map_values(.key) as $pieces |
grade($raw; $reference[0]; $arm; $cohort; $pieces)
