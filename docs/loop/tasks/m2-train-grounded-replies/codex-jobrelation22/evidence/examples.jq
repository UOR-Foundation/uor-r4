group_by([.order,.ending,.fourth,.wording])|
 map(.[0]|.arms|=with_entries(.value|=map(del(.handoff,.receipt,.steps,.relation_receipt))))
