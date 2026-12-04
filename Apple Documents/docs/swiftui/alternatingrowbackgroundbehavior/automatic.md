---
title: "automatic"
path: /documentation/swiftui/alternatingrowbackgroundbehavior/automatic
url: https://developer.apple.com/documentation/swiftui/alternatingrowbackgroundbehavior/automatic
kind: property
module: SwiftUI
platforms: "macOS 14.0+"
---

# automatic

*Type Property*

The automatic alternating row background behavior.

**Availability:** macOS 14.0+

```swift
static let automatic: AlternatingRowBackgroundBehavior
```

## Discussion

This defers to default component behavior for alternating row backgrounds. Some components, such as `Table` on macOS, will default to having alternating row backgrounds; while List does not.

## See Also

### Getting alternating row background behavior

- [`enabled`](enabled.md) — Alternating rows will be enabled for applicable views.
- [`disabled`](disabled.md) — Alternating rows will be disabled for applicable views.
