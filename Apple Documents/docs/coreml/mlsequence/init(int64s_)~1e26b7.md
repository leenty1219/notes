---
title: "init(int64s:)"
path: /documentation/coreml/mlsequence/init(int64s:)
url: https://developer.apple.com/documentation/coreml/mlsequence/init(int64s:)
kind: init
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(int64s:)

*Initializer*

Creates a sequence of integers from an array of numbers.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
convenience init(int64s int64Values: [NSNumber])
```

## Parameters

- `int64Values`: An array of integer values represented as [`NSNumber`](../../foundation/nsnumber.md) instances.

## See Also

### Creating a sequence

- [`init(strings:)`](init(strings_)~dcbd56.md) — Creates a sequence of strings from a string array.
- [`init(empty:)`](init(empty_)~b087b7.md) — Creates an empty sequence of strings or integers.
