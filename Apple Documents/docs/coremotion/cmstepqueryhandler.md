---
title: "CMStepQueryHandler"
path: /documentation/coremotion/cmstepqueryhandler
url: https://developer.apple.com/documentation/coremotion/cmstepqueryhandler
kind: typealias
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+"
---

# CMStepQueryHandler

*Type Alias*

A block that reports the number of steps for a query operation.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+

```swift
typealias CMStepQueryHandler = (Int, (any Error)?) -> Void
```

## Discussion

This block takes two parameters:

- **`numberOfSteps`**: The number of steps that occurred between the start and end times specified by the query.
- **`error`**: An error object indicating that there was a problem gathering the data or `nil` if the number of steps was determined correctly.

## See Also

### Getting Historical Step Counting Data

- [`queryStepCountStarting(from:to:to:withHandler:)`](cmstepcounter/querystepcountstarting(from_to_to_withhandler_)~9e7231.md) — Gathers and returns historical step count data for the specified time period. *(deprecated)*
