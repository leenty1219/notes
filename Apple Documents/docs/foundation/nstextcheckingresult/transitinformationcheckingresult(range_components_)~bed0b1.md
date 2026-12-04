---
title: "transitInformationCheckingResult(range:components:)"
path: /documentation/foundation/nstextcheckingresult/transitinformationcheckingresult(range:components:)
url: https://developer.apple.com/documentation/foundation/nstextcheckingresult/transitinformationcheckingresult(range:components:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# transitInformationCheckingResult(range:components:)

*Type Method*

Creates and returns a text checking result with the specified transit information.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func transitInformationCheckingResult(range: NSRange, components: [NSTextCheckingKey : String]) -> NSTextCheckingResult
```

## Parameters

- `range`: The range of the detected result.
- `components`: A dictionary containing the transit components. The currently supported keys are [`airline`](../nstextcheckingkey/airline.md) and [`flight`](../nstextcheckingkey/flight.md).

## Return Value

Returns an `NSTextCheckingResult` with the specified [`range`](range.md) and a [`resultType`](resulttype.md) of [`transitInformation`](checkingtype/transitinformation.md).
