---
title: "contains(_:)"
path: /documentation/foundation/nsdateinterval/contains(_:)
url: https://developer.apple.com/documentation/foundation/nsdateinterval/contains(_:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# contains(_:)

*Instance Method*

Indicates whether the receiver contains the specified date.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func contains(_ date: Date) -> Bool
```

## Parameters

- `date`: The date for which to test membership of the date interval.

## Return Value

[`true`](../../swift/true.md) if the receiver contains `date`. Otherwise, [`false`](../../swift/false.md).
