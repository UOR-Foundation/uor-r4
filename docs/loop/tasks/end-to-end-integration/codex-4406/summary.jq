# Public results omit private input text and complete reference or output sequences.
{schema,cap,summaries,fit_rows:[
 .rows[]|select(.cohort=="fit" or .cohort=="paraphrase")|
 {arm,cohort,id,pair,stop,emission_changed_from_frozen,
  assignments:(.assignments|with_entries(.value|=del(.target,.expected,.emitted)))}],
 fit_pairs:[.pairs[]|select(.cohort=="fit" or .cohort=="paraphrase")]}
