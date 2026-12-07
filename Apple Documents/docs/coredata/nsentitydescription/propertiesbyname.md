---
title: "propertiesByName"
path: /documentation/coredata/nsentitydescription/propertiesbyname
url: https://developer.apple.com/documentation/coredata/nsentitydescription/propertiesbyname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# propertiesByName

*Instance Property*

A dictionary containing the properties of the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var propertiesByName: [String : NSPropertyDescription] { get }
```

## Discussion

The keys in the dictionary are the property names and the values are instances of [`NSAttributeDescription`](../nsattributedescription.md) and/or [`NSRelationshipDescription`](../nsrelationshipdescription.md).

## See Also

### Working with properties

- [`properties`](properties.md) — An array containing the properties of the receiver.
- [`attributesByName`](attributesbyname.md) — The attributes of the receiver in a dictionary.
- [`relationshipsByName`](relationshipsbyname.md) — The relationships of the receiver in a dictionary.
- [`relationships(forDestination:)`](relationships(fordestination_)~109c78.md) — Returns an array containing the relationships of the receiver where the entity description of the relationship is a given entity.
