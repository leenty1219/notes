---
title: "percentModerate"
path: /documentation/coremotion/cmtremorresult/percentmoderate
url: https://developer.apple.com/documentation/coremotion/cmtremorresult/percentmoderate
kind: property
module: Core Motion
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+"
---

# percentModerate

*Instance Property*

The percentage of time when a tremor was likely, and the displacement amplitude was moderate.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+

```swift
var percentModerate: Float { get }
```

## See Also

### Accessing Tremor Data

- [`percentUnknown`](percentunknown.md) — The percentage of time when the algorithm couldn’t make a determination.
- [`percentNone`](percentnone.md) — The percentage of time when no tremor was detected.
- [`percentSlight`](percentslight.md) — The percentage of time when a tremor was likely, and the displacement amplitude was slight.
- [`percentMild`](percentmild.md) — The percentage of time when a tremor was likely, and the displacement amplitude was mild.
- [`percentStrong`](percentstrong.md) — The percentage of time when a tremor was likely, and the displacement amplitude was strong.
