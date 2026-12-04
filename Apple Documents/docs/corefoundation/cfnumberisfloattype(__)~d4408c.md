---
title: "CFNumberIsFloatType(_:)"
path: /documentation/corefoundation/cfnumberisfloattype(_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumberisfloattype(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberIsFloatType(_:)

*Function*

Determines whether a CFNumber object contains a value stored as one of the defined floating point types.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberIsFloatType(_ number: CFNumber!) -> Bool
```

## Parameters

- `number`: The CFNumber object to examine.

## Return Value

`true` if `number`’s value is one of the defined floating point types, otherwise `false`. The valid floating point types are listed in [`CFNumberType`](cfnumbertype.md).

## See Also

### Getting Information About Numbers

- [`CFNumberGetByteSize(_:)`](cfnumbergetbytesize(__)~d288bf.md) — Returns the number of bytes used by a CFNumber object to store its value.
- [`CFNumberGetType(_:)`](cfnumbergettype(__)~48fad6.md) — Returns the type used by a CFNumber object to store its value.
- [`CFNumberGetValue(_:_:_:)`](cfnumbergetvalue(______)~697051.md) — Obtains the value of a CFNumber object cast to a specified type.
