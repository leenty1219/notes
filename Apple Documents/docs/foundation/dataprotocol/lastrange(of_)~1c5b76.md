---
title: "lastRange(of:)"
path: /documentation/foundation/dataprotocol/lastrange(of:)
url: https://developer.apple.com/documentation/foundation/dataprotocol/lastrange(of:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# lastRange(of:)

*Instance Method*

Returns the last found range of the type’s data buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func lastRange<D>(of data: D) -> Range<Self.Index>? where D : DataProtocol
```

## Parameters

- `data`: The data sequence to find.

## Return Value

The range, if found, of the last match of the provided data sequence.

## Discussion

An example of searching a data buffer for the last match:

```swift
let data: [UInt8] = [0, 1, 2, 3, 0, 1, 2, 3]
let pattern: [UInt8] = [2, 3]

let match = data.lastRange(of: pattern)
// match == 6..<8

```

## See Also

### Searching Within Data

- [`firstRange(of:)`](firstrange(of_)~9595e9.md) — Returns the first found range of the type’s data buffer.
- [`firstRange(of:in:)`](firstrange(of_in_)~fad28e.md) — Returns the first found range of the type’s data buffer.
- [`lastRange(of:in:)`](lastrange(of_in_)~8d45c5.md) — Returns the last found range of the type’s data buffer.
