---
title: "firstRange(of:)"
path: /documentation/foundation/dataprotocol/firstrange(of:)
url: https://developer.apple.com/documentation/foundation/dataprotocol/firstrange(of:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# firstRange(of:)

*Instance Method*

Returns the first found range of the type’s data buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func firstRange<D>(of data: D) -> Range<Self.Index>? where D : DataProtocol
```

## Parameters

- `data`: The data sequence to find.

## Return Value

The range, if found, of the first match of the provided data sequence.

## Discussion

An example of searching a data buffer converted from a string:

```swift
let data = "0123456789".data(using: .utf8)!
let pattern = "456".data(using: .utf8)!
let foundRange = data.firstRange(of: pattern)

// foundRange == Range(4..<7)
```

## See Also

### Searching Within Data

- [`firstRange(of:in:)`](firstrange(of_in_)~fad28e.md) — Returns the first found range of the type’s data buffer.
- [`lastRange(of:)`](lastrange(of_)~1c5b76.md) — Returns the last found range of the type’s data buffer.
- [`lastRange(of:in:)`](lastrange(of_in_)~8d45c5.md) — Returns the last found range of the type’s data buffer.
