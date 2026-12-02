def check_stop($old):
    . as $actual | .post_home_receipt as $receipt
    | if $receipt == null then
        del(.post_home_receipt) == ($old | del(.post_home_receipt))
      else
        $receipt.pending == "stop"
        and $receipt.status == "selected"
        and $receipt.incoming_cursor == $receipt.home_span[1]
        and $receipt.lookup_cursor == $receipt.home_span[1]
        and $receipt.period_source == $receipt.home_span[1]
        and $receipt.first_release_index == .release_receipts[0].index
        and $receipt.period_index + 1 == $receipt.index
        and $receipt.selected_layer == "ladder"
        and $receipt.donor_pair_key == 393486451
        and $receipt.selected_count == 9 and $receipt.selected_slot == 0
        and $receipt.ladder_read.token == 1
        and $receipt.ladder_read.output_order == 2
        and any($receipt.ladder_read.rows[]; .key == 393486451
            and .output == 1 and .trust == [0,8] and any(.slots[]; . == [0,1,9]))
        and $old.post_home_receipt == (
            $receipt | .pending = null | .status = "native" |
            .donor_suffix = null | .donor_pair_key = null | .selected_layer = null |
            .selected_count = null | .selected_slot = null |
            .ladder_origin = null | .ladder_read = null)
        and .release_receipts == $old.release_receipts
        and .steps[:$receipt.index] == $old.steps[:$receipt.index]
        and (.steps | length) == $receipt.index + 1
        and .terminal == "eos"
        and (.steps[$receipt.index] | .action == "native_eos" and .stock_token == 1
            and .source == null and .emitted == 1 and .raw[0] == 2 and .proposal_raw == .raw)
      end;

.[0].rows as $native | .[1].rows as $job | .[2].rows as $stop |
{
  rows: ($native | length),
  native_reached: ([$native[].passes[].post_home_receipt | select(. != null)] | length),
  stop_selected: ([$stop[].passes[].post_home_receipt | select(.status == "selected")] | length),
  stop_unreached: ([$stop[].passes[].post_home_receipt | select(. == null)] | length),
  job_native: ($native == ($job | map(.passes |= map(
      if .post_home_receipt == null then . else .post_home_receipt.pending = null end)))),
  stop_exact_prefix: all(range(0; $stop | length); . as $i |
    $native[$i].id == $stop[$i].id and all(range(0; $stop[$i].passes | length); . as $j |
      $stop[$i].passes[$j] | check_stop($native[$i].passes[$j])))
}
| select(.rows == 64 and .native_reached > 0 and .stop_selected > 0 and
    .stop_unreached > 0 and .job_native and .stop_exact_prefix)
