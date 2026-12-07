---
title: "attributesByName"
path: /documentation/coredata/nsentitydescription/attributesbyname
url: https://developer.apple.com/documentation/coredata/nsentitydescription/attributesbyname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# attributesByName

*Instance Property*

The attributes of the receiver in a dictionary.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var attributesByName: [String : NSAttributeDescription] { get }
```

## Discussion

The keys in the dictionary are the attribute names and the values are instances of [`NSAttributeDescription`](../nsattributedescription.md). .

## See Also

### Working with properties

- [`propertiesByName`](propertiesbyname.md) — A dictionary containing the properties of the receiver.
- [`properties`](properties.md) — An array containing the properties of the receiver.
- [`relationshipsByName`](relationshipsbyname.md) — The relationships of the receiver in a dictionary.
- [`relationships(forDestination:)`](relationships(fordestination_)~109c78.md) — Returns an array containing the relationships of the receiver where the entity description of the relationship is a given entity.
