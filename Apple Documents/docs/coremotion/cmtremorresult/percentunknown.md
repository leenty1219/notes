---
title: "percentUnknown"
path: /documentation/coremotion/cmtremorresult/percentunknown
url: https://developer.apple.com/documentation/coremotion/cmtremorresult/percentunknown
kind: property
module: Core Motion
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+"
---

# percentUnknown

*Instance Property*

The percentage of time when the algorithm couldn’t make a determination.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+

```swift
var percentUnknown: Float { get }
```

## Discussion

Both active motion and low signal level can cause `percentUnknown` results.

## See Also

### Accessing Tremor Data

- [`percentNone`](percentnone.md) — The percentage of time when no tremor was detected.
- [`percentSlight`](percentslight.md) — The percentage of time when a tremor was likely, and the displacement amplitude was slight.
- [`percentMild`](percentmild.md) — The percentage of time when a tremor was likely, and the displacement amplitude was mild.
- [`percentModerate`](percentmoderate.md) — The percentage of time when a tremor was likely, and the displacement amplitude was moderate.
- [`percentStrong`](percentstrong.md) — The percentage of time when a tremor was likely, and the displacement amplitude was strong.
