---
title: "CFNumberGetValue(_:_:_:)"
path: /documentation/corefoundation/cfnumbergetvalue(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumbergetvalue(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberGetValue(_:_:_:)

*Function*

Obtains the value of a CFNumber object cast to a specified type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberGetValue(_ number: CFNumber!, _ theType: CFNumberType, _ valuePtr: UnsafeMutableRawPointer!) -> Bool
```

## Parameters

- `number`: The CFNumber object to examine.
- `theType`: A constant that specifies the data type to return. See [`CFNumberType`](cfnumbertype.md) for a list of possible values.
- `valuePtr`: On return, contains the value of `number`.

## Return Value

`true` if the operation was successful, otherwise `false`.

## Discussion

If the argument type differs from the return type, and the conversion is lossy or the return value is out of range, then this function passes back an approximate value in `valuePtr` and returns `false`.

## See Also

### Getting Information About Numbers

- [`CFNumberGetByteSize(_:)`](cfnumbergetbytesize(__)~d288bf.md) — Returns the number of bytes used by a CFNumber object to store its value.
- [`CFNumberGetType(_:)`](cfnumbergettype(__)~48fad6.md) — Returns the type used by a CFNumber object to store its value.
- [`CFNumberIsFloatType(_:)`](cfnumberisfloattype(__)~d4408c.md) — Determines whether a CFNumber object contains a value stored as one of the defined floating point types.
