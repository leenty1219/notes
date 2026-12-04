---
title: "protocol_addProperty(_:_:_:_:_:_:)"
path: /documentation/objectivec/protocol_addproperty(_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/objectivec/protocol_addproperty(_:_:_:_:_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# protocol_addProperty(_:_:_:_:_:_:)

*Function*

Adds a property to a protocol that is under construction.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func protocol_addProperty(_ proto: Protocol, _ name: UnsafePointer<CChar>, _ attributes: UnsafePointer<objc_property_attribute_t>?, _ attributeCount: UInt32, _ isRequiredProperty: Bool, _ isInstanceProperty: Bool)
```

## Parameters

- `proto`: The protocol you want to add a property to.
- `name`: The name of the property you want to add.
- `attributes`: An array of property attributes.
- `attributeCount`: The number of properties in `attributes`.
- `isRequiredProperty`: A Boolean indicating whether the property’s accessor methods are required methods of the `proto` protocol. If [`YES`](yes.md), the property’s accessor methods are required methods; if [`NO`](no.md), the property’s accessor methods are optional methods.
- `isInstanceProperty`: A Boolean indicating whether the property’s accessor methods are instance methods. If [`YES`](yes.md), the property’s accessor methods are instance methods. [`YES`](yes.md) is the only value allowed for a property. As a result, if you set this value to [`NO`](no.md), the property will not be added to the protocol.

## Discussion

The protocol you want to add the property to must be under construction—allocated but not yet registered with the Objective-C runtime (via the [`objc_registerProtocol(_:)`](objc_registerprotocol(__)~9ce30d.md) function).

## See Also

### Working with Protocols

- [`objc_getProtocol(_:)`](objc_getprotocol(__)~fb6352.md) — Returns a specified protocol.
- [`objc_copyProtocolList(_:)`](objc_copyprotocollist(__)~321771.md) — Returns an array of all the protocols known to the runtime.
- [`objc_allocateProtocol(_:)`](objc_allocateprotocol(__)~4dd1c0.md) — Creates a new protocol instance.
- [`objc_registerProtocol(_:)`](objc_registerprotocol(__)~9ce30d.md) — Registers a newly created protocol with the Objective-C runtime.
- [`protocol_addMethodDescription(_:_:_:_:_:)`](protocol_addmethoddescription(__________)~4d855b.md) — Adds a method to a protocol.
- [`protocol_addProtocol(_:_:)`](protocol_addprotocol(____)~173ffa.md) — Adds a registered protocol to another protocol that is under construction.
- [`protocol_getName(_:)`](protocol_getname(__)~c1ae4d.md) — Returns the name of a protocol.
- [`protocol_isEqual(_:_:)`](protocol_isequal(____)~7f59e5.md) — Returns a Boolean value that indicates whether two protocols are equal.
- [`protocol_copyMethodDescriptionList(_:_:_:_:)`](protocol_copymethoddescriptionlist(________)~1aa713.md) — Returns an array of method descriptions of methods meeting a given specification for a given protocol.
- [`protocol_getMethodDescription(_:_:_:_:)`](protocol_getmethoddescription(________)~dacce1.md) — Returns a method description structure for a specified method of a given protocol.
- [`protocol_copyPropertyList(_:_:)`](protocol_copypropertylist(____)~76da71.md) — Returns an array of the properties declared by a protocol.
- [`protocol_getProperty(_:_:_:_:)`](protocol_getproperty(________)~20f353.md) — Returns the specified property of a given protocol.
- [`protocol_copyProtocolList(_:_:)`](protocol_copyprotocollist(____)~d289da.md) — Returns an array of the protocols adopted by a protocol.
- [`protocol_conformsToProtocol(_:_:)`](protocol_conformstoprotocol(____)~80be34.md) — Returns a Boolean value that indicates whether one protocol conforms to another protocol.
