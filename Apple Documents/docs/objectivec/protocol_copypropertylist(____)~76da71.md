---
title: "protocol_copyPropertyList(_:_:)"
path: /documentation/objectivec/protocol_copypropertylist(_:_:)
url: https://developer.apple.com/documentation/objectivec/protocol_copypropertylist(_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# protocol_copyPropertyList(_:_:)

*Function*

Returns an array of the properties declared by a protocol.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func protocol_copyPropertyList(_ proto: Protocol, _ outCount: UnsafeMutablePointer<UInt32>?) -> UnsafeMutablePointer<objc_property_t>?
```

## Parameters

- `proto`: A protocol.
- `outCount`: Upon return, contains the number of elements in the returned array.

## Return Value

A C array of pointers of type `objc_property_t` describing the properties declared by `proto`. Any properties declared by other protocols adopted by this protocol are not included. The array contains `*outCount` pointers followed by a `NULL` terminator. You must free the array with `free()`.

## Discussion

If the protocol declares no properties, `NULL` is returned and `*outCount` is `0`.

## See Also

### Working with Protocols

- [`objc_getProtocol(_:)`](objc_getprotocol(__)~fb6352.md) — Returns a specified protocol.
- [`objc_copyProtocolList(_:)`](objc_copyprotocollist(__)~321771.md) — Returns an array of all the protocols known to the runtime.
- [`objc_allocateProtocol(_:)`](objc_allocateprotocol(__)~4dd1c0.md) — Creates a new protocol instance.
- [`objc_registerProtocol(_:)`](objc_registerprotocol(__)~9ce30d.md) — Registers a newly created protocol with the Objective-C runtime.
- [`protocol_addMethodDescription(_:_:_:_:_:)`](protocol_addmethoddescription(__________)~4d855b.md) — Adds a method to a protocol.
- [`protocol_addProtocol(_:_:)`](protocol_addprotocol(____)~173ffa.md) — Adds a registered protocol to another protocol that is under construction.
- [`protocol_addProperty(_:_:_:_:_:_:)`](protocol_addproperty(____________)~b0569e.md) — Adds a property to a protocol that is under construction.
- [`protocol_getName(_:)`](protocol_getname(__)~c1ae4d.md) — Returns the name of a protocol.
- [`protocol_isEqual(_:_:)`](protocol_isequal(____)~7f59e5.md) — Returns a Boolean value that indicates whether two protocols are equal.
- [`protocol_copyMethodDescriptionList(_:_:_:_:)`](protocol_copymethoddescriptionlist(________)~1aa713.md) — Returns an array of method descriptions of methods meeting a given specification for a given protocol.
- [`protocol_getMethodDescription(_:_:_:_:)`](protocol_getmethoddescription(________)~dacce1.md) — Returns a method description structure for a specified method of a given protocol.
- [`protocol_getProperty(_:_:_:_:)`](protocol_getproperty(________)~20f353.md) — Returns the specified property of a given protocol.
- [`protocol_copyProtocolList(_:_:)`](protocol_copyprotocollist(____)~d289da.md) — Returns an array of the protocols adopted by a protocol.
- [`protocol_conformsToProtocol(_:_:)`](protocol_conformstoprotocol(____)~80be34.md) — Returns a Boolean value that indicates whether one protocol conforms to another protocol.
