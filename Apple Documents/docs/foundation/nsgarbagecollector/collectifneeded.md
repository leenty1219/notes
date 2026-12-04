---
title: "collectIfNeeded"
path: /documentation/foundation/nsgarbagecollector/collectifneeded
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/collectifneeded
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# collectIfNeeded

*Instance Method*

Tells the receiver to collect if memory consumption thresholds have been exceeded.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
- (void) collectIfNeeded;
```

## Discussion

You use this method to indicate to the collector that there is an opportunity to perform a collection. Collection is subject to interruption on user input.

## See Also

### Triggering Collection

- [`collectExhaustively`](collectexhaustively.md) — Tells the receiver to collect iteratively. *(deprecated)*
