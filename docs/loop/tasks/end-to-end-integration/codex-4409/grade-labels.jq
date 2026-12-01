if .schema != "uor-r4.4408-crossed-facts-grade/1" or
   [.arms[].arm] != ["frozen", "single", "crossed"] then error("wrong grader contract")
else .schema = "uor-r4.4409-matched-native-grade/1"
  | .arms[1].arm = "head" | .arms[2].arm = "pkm"
end
