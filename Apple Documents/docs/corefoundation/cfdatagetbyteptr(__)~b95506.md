---
title: "CFDataGetBytePtr(_:)"
path: /documentation/corefoundation/cfdatagetbyteptr(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatagetbyteptr(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataGetBytePtr(_:)

*Function*

Returns a read-only pointer to the bytes of a CFData object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataGetBytePtr(_ theData: CFData!) -> UnsafePointer<UInt8>!
```

## Parameters

- `theData`: The CFData object to examine.

## Return Value

A read-only pointer to the bytes associated with `theData`.

## Discussion

This function is guaranteed to return a pointer to a CFData object’s internal bytes. CFData, unlike CFString, does not hide its internal storage.

## See Also

### Examining a CFData Object

- [`CFDataGetBytes(_:_:_:)`](cfdatagetbytes(______)~c29699.md) — Copies the byte contents of a CFData object to an external buffer.
- [`CFDataGetLength(_:)`](cfdatagetlength(__)~e830d9.md) — Returns the number of bytes contained by a CFData object.
- [`CFDataFind(_:_:_:_:)`](cfdatafind(________)~0984f5.md) — Finds and returns the range within a data object of the first occurrence of the given data, within a given range, subject to any given options.
