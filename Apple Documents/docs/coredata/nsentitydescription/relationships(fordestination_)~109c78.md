---
title: "relationships(forDestination:)"
path: /documentation/coredata/nsentitydescription/relationships(fordestination:)
url: https://developer.apple.com/documentation/coredata/nsentitydescription/relationships(fordestination:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# relationships(forDestination:)

*Instance Method*

Returns an array containing the relationships of the receiver where the entity description of the relationship is a given entity.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func relationships(forDestination entity: NSEntityDescription) -> [NSRelationshipDescription]
```

## Parameters

- `entity`: An entity description.

## Return Value

An array containing the relationships of the receiver where the entity description of the relationship is `entity`. Elements in the array are instances of [`NSRelationshipDescription`](../nsrelationshipdescription.md).

## See Also

### Working with properties

- [`propertiesByName`](propertiesbyname.md) — A dictionary containing the properties of the receiver.
- [`properties`](properties.md) — An array containing the properties of the receiver.
- [`attributesByName`](attributesbyname.md) — The attributes of the receiver in a dictionary.
- [`relationshipsByName`](relationshipsbyname.md) — The relationships of the receiver in a dictionary.
