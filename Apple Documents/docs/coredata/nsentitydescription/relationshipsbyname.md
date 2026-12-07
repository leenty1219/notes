---
title: "relationshipsByName"
path: /documentation/coredata/nsentitydescription/relationshipsbyname
url: https://developer.apple.com/documentation/coredata/nsentitydescription/relationshipsbyname
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# relationshipsByName

*Instance Property*

The relationships of the receiver in a dictionary.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var relationshipsByName: [String : NSRelationshipDescription] { get }
```

## Discussion

The keys in the dictionary are the relationship names and the values are instances of [`NSRelationshipDescription`](../nsrelationshipdescription.md).

## See Also

### Working with properties

- [`propertiesByName`](propertiesbyname.md) — A dictionary containing the properties of the receiver.
- [`properties`](properties.md) — An array containing the properties of the receiver.
- [`attributesByName`](attributesbyname.md) — The attributes of the receiver in a dictionary.
- [`relationships(forDestination:)`](relationships(fordestination_)~109c78.md) — Returns an array containing the relationships of the receiver where the entity description of the relationship is a given entity.
