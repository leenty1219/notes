---
title: "CFDataGetLength(_:)"
path: /documentation/corefoundation/cfdatagetlength(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdatagetlength(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataGetLength(_:)

*Function*

Returns the number of bytes contained by a CFData object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataGetLength(_ theData: CFData!) -> CFIndex
```

## Parameters

- `theData`: The CFData object to examine.

## Return Value

An index that specifies the number of bytes in `theData`.

## See Also

### Examining a CFData Object

- [`CFDataGetBytePtr(_:)`](cfdatagetbyteptr(__)~b95506.md) — Returns a read-only pointer to the bytes of a CFData object.
- [`CFDataGetBytes(_:_:_:)`](cfdatagetbytes(______)~c29699.md) — Copies the byte contents of a CFData object to an external buffer.
- [`CFDataFind(_:_:_:_:)`](cfdatafind(________)~0984f5.md) — Finds and returns the range within a data object of the first occurrence of the given data, within a given range, subject to any given options.
