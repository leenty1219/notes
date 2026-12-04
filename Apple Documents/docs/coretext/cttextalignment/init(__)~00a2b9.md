---
title: "init(_:)"
path: /documentation/coretext/cttextalignment/init(_:)
url: https://developer.apple.com/documentation/coretext/cttextalignment/init(_:)
kind: init
module: Core Text
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(_:)

*Initializer*

Converts a UIKit text alignment constant value to the matching constant value that Core Text uses.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(_ nsTextAlignment: NSTextAlignment)
```

## Parameters

- `nsTextAlignment`: The UIKit text alignment constant you want to convert.

## Return Value

The Core Text alignment that corresponds to the value specified in `nsTextAlignment`.

## Discussion

Use this function when you need to map between the UIKit and Core Text constants for text alignment.
