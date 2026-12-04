---
title: "CFNumberGetType(_:)"
path: /documentation/corefoundation/cfnumbergettype(_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumbergettype(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberGetType(_:)

*Function*

Returns the type used by a CFNumber object to store its value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberGetType(_ number: CFNumber!) -> CFNumberType
```

## Parameters

- `number`: The CFNumber object to examine.

## Return Value

A constant that indicates the data type of the value contained in `number`. See [`CFNumberType`](cfnumbertype.md) for a list of possible values.

## Discussion

The type specified in the call to [`CFNumberCreate(_:_:_:)`](cfnumbercreate(______)~005584.md) is not necessarily preserved when a new CFNumber object is created—it uses whatever internal storage type the creation function deems appropriate.

## See Also

### Getting Information About Numbers

- [`CFNumberGetByteSize(_:)`](cfnumbergetbytesize(__)~d288bf.md) — Returns the number of bytes used by a CFNumber object to store its value.
- [`CFNumberGetValue(_:_:_:)`](cfnumbergetvalue(______)~697051.md) — Obtains the value of a CFNumber object cast to a specified type.
- [`CFNumberIsFloatType(_:)`](cfnumberisfloattype(__)~d4408c.md) — Determines whether a CFNumber object contains a value stored as one of the defined floating point types.
