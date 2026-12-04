---
title: "classDescription"
path: /documentation/objectivec/nsobject-swift.class/classdescription
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/classdescription
kind: property
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# classDescription

*Instance Property*

An object containing information about the attributes and relationships of the receiver’s class.

**Availability:** Mac Catalyst, macOS

```swift
@NSCopying var classDescription: NSClassDescription { get }
```

## See Also

### Working with Class Descriptions

- [`attributeKeys`](attributekeys.md) — An array of `NSString` objects containing the names of immutable values that instances of the receiver’s class contain.
- [`inverse(forRelationshipKey:)`](inverse(forrelationshipkey_)~1fc059.md) — For a given key that defines the name of the relationship from the receiver’s class to another class, returns the name of the relationship from the other class to the receiver’s class.
- [`toManyRelationshipKeys`](tomanyrelationshipkeys.md) — An array containing the keys for the to-many relationship properties of the receiver.
- [`toOneRelationshipKeys`](toonerelationshipkeys.md) — The keys for the to-one relationship properties of the receiver, if any.
