---
title: "CFDataGetBytes(_:_:_:)"
path: /documentation/corefoundation/cfdatagetbytes(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatagetbytes(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataGetBytes(_:_:_:)

*Function*

Copies the byte contents of a CFData object to an external buffer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataGetBytes(_ theData: CFData!, _ range: CFRange, _ buffer: UnsafeMutablePointer<UInt8>!)
```

## Parameters

- `theData`: The CFData object to examine.
- `range`: The range of bytes in `theData` to get. To get all of the contents, pass `CFRangeMake(0,CFDataGetLength(theData))`.
- `buffer`: A pointer to the byte buffer of length `range.length` that is allocated on the stack or heap. On return, the buffer contains the requested range of bytes.

## See Also

### Examining a CFData Object

- [`CFDataGetBytePtr(_:)`](cfdatagetbyteptr(__)~b95506.md) — Returns a read-only pointer to the bytes of a CFData object.
- [`CFDataGetLength(_:)`](cfdatagetlength(__)~e830d9.md) — Returns the number of bytes contained by a CFData object.
- [`CFDataFind(_:_:_:_:)`](cfdatafind(________)~0984f5.md) — Finds and returns the range within a data object of the first occurrence of the given data, within a given range, subject to any given options.
