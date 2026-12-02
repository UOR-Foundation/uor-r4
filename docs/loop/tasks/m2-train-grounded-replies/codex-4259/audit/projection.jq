include "raw";

reduce inputs as $doc ({};
  (input_filename | split("/")[-3:]) as [$arm,$view,$name] |
  require($view=="trace" and ($arm=="baseline" or $arm=="native-native") and .[$name][$arm]==null;
    "duplicate or unexpected baseline trace") |
  .[$name][$arm]=($doc|control_projection)) |
to_entries[] |
{id:(.key|rtrimstr(".json")),equal:(.value.baseline!=null and .value.baseline==.value["native-native"])}
