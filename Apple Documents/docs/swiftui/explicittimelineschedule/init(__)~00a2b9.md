---
title: "init(_:)"
path: /documentation/swiftui/explicittimelineschedule/init(_:)
url: https://developer.apple.com/documentation/swiftui/explicittimelineschedule/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:)

*Initializer*

Creates a schedule composed of an explicit sequence of dates.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(_ dates: Entries)
```

## Parameters

- `dates`: The sequence of dates at which a timeline view updates. Use a monotonically increasing sequence of dates, and ensure that at least one is in the future.

## Discussion

Use the [`entries(from:mode:)`](entries(from_mode_)~837a7c.md) method to get the sequence of dates.
