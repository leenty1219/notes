---
title: "properties"
path: /documentation/coredata/nsentitydescription/properties
url: https://developer.apple.com/documentation/coredata/nsentitydescription/properties
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# properties

*Instance Property*

An array containing the properties of the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var properties: [NSPropertyDescription] { get set }
```

## Discussion

The elements in the array are instances of [`NSAttributeDescription`](../nsattributedescription.md), [`NSRelationshipDescription`](../nsrelationshipdescription.md), and/or [`NSFetchedPropertyDescription`](../nsfetchedpropertydescription.md).

### Special Considerations

Setting the properties raises an exception if the receiver’s model has been used by an object graph manager.

## See Also

### Working with properties

- [`propertiesByName`](propertiesbyname.md) — A dictionary containing the properties of the receiver.
- [`attributesByName`](attributesbyname.md) — The attributes of the receiver in a dictionary.
- [`relationshipsByName`](relationshipsbyname.md) — The relationships of the receiver in a dictionary.
- [`relationships(forDestination:)`](relationships(fordestination_)~109c78.md) — Returns an array containing the relationships of the receiver where the entity description of the relationship is a given entity.
