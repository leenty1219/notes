---
title: "toOneRelationshipKeys"
path: /documentation/foundation/nsclassdescription/toonerelationshipkeys
url: https://developer.apple.com/documentation/foundation/nsclassdescription/toonerelationshipkeys
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# toOneRelationshipKeys

*Instance Property*

Overridden by subclasses to return the keys for the to-one relationship properties of instances of the described class.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var toOneRelationshipKeys: [String] { get }
```

## Return Value

An array of `NSString` objects containing the names of the to-one relationship properties of instances of the described class.

## Discussion

To-one relationship properties are single objects.

If you have an instance of the class the receiver describes, you can use the `NSObject` instance method [`toOneRelationshipKeys`](../../objectivec/nsobject-swift.class/toonerelationshipkeys.md) instead.

## See Also

### Related Documentation

- [`attributeKeys`](attributekeys.md) — Overridden by subclasses to return the names of attributes of instances of the described class.

### Relationship keys

- [`inverse(forRelationshipKey:)`](inverse(forrelationshipkey_)~1fc059.md) — Overridden by subclasses to return the name of the inverse relationship from a relationship specified by a given key.
- [`toManyRelationshipKeys`](tomanyrelationshipkeys.md) — Overridden by subclasses to return the keys for the to-many relationship properties of instances of the described class.
