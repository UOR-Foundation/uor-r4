def needs($ok; $reason): if $ok then . else error($reason) end;
def role($id):
  if $id=="5ad1746b645df0001a2d1c7a" or $id=="5ad1746b645df0001a2d1c7b" then "related_birth_event_non_year_question"
  elif $id=="5ad1746b645df0001a2d1c7c" or $id=="5ad1746b645df0001a2d1c7d" or $id=="5ad1746b645df0001a2d1c7e" then "other_claim"
  else error("unreviewed source question ID") end;
.paragraphs as $paragraphs |
[$paragraphs[].impossible_questions[]|. + {role:role(.original_squad_id)}] as $questions |
[$questions[].plausible_answer_sites[]] as $sites |
needs(($paragraphs|length)==2 and ($questions|length)==5 and ($sites|length)==5;
      "unexpected accepted source census") |
needs(all($sites[]; . as $site | ($site.matched_numeric_text|not)
  and ($site.overlap_by_byte|any|not) and ($site.overlap_by_original_token|any|not)
  and ($site.contains_full_numeric_source_ids|any|not));
  "matched numeric plausible site requires a separate blind review") |
{schema,selected_packet_sha256,tokenizer_sha256,
 accepted_paragraphs:($paragraphs|length),
 passage_counts:[$paragraphs[]|{pair_id,all_original_questions:.original_question_count,
                               impossible_questions:(.impossible_questions|length)}],
 original_question_count:([$paragraphs[].original_question_count]|add),
 genuine_human_impossible_questions:($questions|length),
 existing_plausible_answer_annotations:($sites|length),
 role_review:($questions|map(.role)|group_by(.)|map({key:.[0],value:length})|from_entries),
 exact_matched_numeric_surface_count:([$sites[]|select(.matched_numeric_text)]|length),
 byte_span_overlap_count:([$sites[]|select(.overlap_by_byte|any)]|length),
 original_token_span_overlap_count:([$sites[]|select(.overlap_by_original_token|any)]|length),
 contains_full_numeric_source_ids_count:([$sites[]|select(.contains_full_numeric_source_ids|any)]|length),
 matched_fact_natural_unsupported_controls:0,
 blind_candidate_packet_prepared:false}
