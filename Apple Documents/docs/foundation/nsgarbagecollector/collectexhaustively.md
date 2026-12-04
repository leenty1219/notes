---
title: "collectExhaustively"
path: /documentation/foundation/nsgarbagecollector/collectexhaustively
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/collectexhaustively
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# collectExhaustively

*Instance Method*

Tells the receiver to collect iteratively.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
- (void) collectExhaustively;
```

## Discussion

You use this method to indicate to the collector that it should perform an exhaustive collection. Collection is subject to interruption on user input.

## See Also

### Triggering Collection

- [`collectIfNeeded`](collectifneeded.md) — Tells the receiver to collect if memory consumption thresholds have been exceeded. *(deprecated)*
