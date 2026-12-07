---
title: "init(dictionary:)"
path: /documentation/coreml/mlfeaturevalue/init(dictionary:)
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/init(dictionary:)
kind: init
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(dictionary:)

*Initializer*

Creates a feature value that contains a dictionary of numbers.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
convenience init(dictionary value: [AnyHashable : NSNumber]) throws
```

## Parameters

- `value`: A dictionary of numbers.

## See Also

### Creating collection feature values

- [`init(sequence:)`](init(sequence_)~d44f44.md) — Creates a feature value that contains a sequence.
