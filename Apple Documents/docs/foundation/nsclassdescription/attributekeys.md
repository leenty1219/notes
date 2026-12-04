---
title: "attributeKeys"
path: /documentation/foundation/nsclassdescription/attributekeys
url: https://developer.apple.com/documentation/foundation/nsclassdescription/attributekeys
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# attributeKeys

*Instance Property*

Overridden by subclasses to return the names of attributes of instances of the described class.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var attributeKeys: [String] { get }
```

## Return Value

An array of `NSString` objects containing the names of attributes of instances of the described class.

## Discussion

For example, a class description that describes Movie objects could return the attribute keys `title`, `dateReleased`, and `rating`.

If you have an instance of the class the receiver describes, you can use the `NSObject` instance method [`attributeKeys`](../../objectivec/nsobject-swift.class/attributekeys.md) instead.

## See Also

### Related Documentation

- [`toManyRelationshipKeys`](tomanyrelationshipkeys.md) — Overridden by subclasses to return the keys for the to-many relationship properties of instances of the described class.
- [`toOneRelationshipKeys`](toonerelationshipkeys.md) — Overridden by subclasses to return the keys for the to-one relationship properties of instances of the described class.
