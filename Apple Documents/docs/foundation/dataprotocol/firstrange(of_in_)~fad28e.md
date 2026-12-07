---
title: "firstRange(of:in:)"
path: /documentation/foundation/dataprotocol/firstrange(of:in:)
url: https://developer.apple.com/documentation/foundation/dataprotocol/firstrange(of:in:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# firstRange(of:in:)

*Instance Method*

Returns the first found range of the type’s data buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func firstRange<D, R>(of: D, in: R) -> Range<Self.Index>? where D : DataProtocol, R : RangeExpression, Self.Index == R.Bound
```

## Parameters

- `of`: The data sequence to find.
- `in`: A range to limit the scope of the search.

## Return Value

The range, if found, of the first match of the provided data sequence.

## Discussion

An example of searching a constrained range within a data buffer for the first match:

```swift
let data: [UInt8] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
let pattern: [UInt8] = [2, 3, 4]

let possibleMatch = data.firstRange(of: pattern, in: 5...9)
// possibleMatch == nil

let match = data.firstRange(of: pattern, in: 2...9)
// match == 2..<5
```

## Default Implementations

### DataProtocol Implementations

- [`firstRange(of:in:)`](firstrange(of_in_)-52f13~fb3557.md) — Returns the first found range of the type’s data buffer.

## See Also

### Searching Within Data

- [`firstRange(of:)`](firstrange(of_)~9595e9.md) — Returns the first found range of the type’s data buffer.
- [`lastRange(of:)`](lastrange(of_)~1c5b76.md) — Returns the last found range of the type’s data buffer.
- [`lastRange(of:in:)`](lastrange(of_in_)~8d45c5.md) — Returns the last found range of the type’s data buffer.
