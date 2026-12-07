---
title: "CFNumberGetByteSize(_:)"
path: /documentation/corefoundation/cfnumbergetbytesize(_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumbergetbytesize(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberGetByteSize(_:)

*Function*

Returns the number of bytes used by a CFNumber object to store its value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberGetByteSize(_ number: CFNumber!) -> CFIndex
```

## Parameters

- `number`: The CFNumber object to examine.

## Return Value

The size in bytes of the value contained in `number`.

## Discussion

Because a CFNumber object might store a value using a type different from that of the original value with which it was created, this function may return a size different from the size of the original value’s type.

## See Also

### Getting Information About Numbers

- [`CFNumberGetType(_:)`](cfnumbergettype(__)~48fad6.md) — Returns the type used by a CFNumber object to store its value.
- [`CFNumberGetValue(_:_:_:)`](cfnumbergetvalue(______)~697051.md) — Obtains the value of a CFNumber object cast to a specified type.
- [`CFNumberIsFloatType(_:)`](cfnumberisfloattype(__)~d4408c.md) — Determines whether a CFNumber object contains a value stored as one of the defined floating point types.
