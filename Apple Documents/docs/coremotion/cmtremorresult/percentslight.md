---
title: "percentSlight"
path: /documentation/coremotion/cmtremorresult/percentslight
url: https://developer.apple.com/documentation/coremotion/cmtremorresult/percentslight
kind: property
module: Core Motion
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+"
---

# percentSlight

*Instance Property*

The percentage of time when a tremor was likely, and the displacement amplitude was slight.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+

```swift
var percentSlight: Float { get }
```

## See Also

### Accessing Tremor Data

- [`percentUnknown`](percentunknown.md) — The percentage of time when the algorithm couldn’t make a determination.
- [`percentNone`](percentnone.md) — The percentage of time when no tremor was detected.
- [`percentMild`](percentmild.md) — The percentage of time when a tremor was likely, and the displacement amplitude was mild.
- [`percentModerate`](percentmoderate.md) — The percentage of time when a tremor was likely, and the displacement amplitude was moderate.
- [`percentStrong`](percentstrong.md) — The percentage of time when a tremor was likely, and the displacement amplitude was strong.
