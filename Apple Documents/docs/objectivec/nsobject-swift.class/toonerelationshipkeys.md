---
title: "toOneRelationshipKeys"
path: /documentation/objectivec/nsobject-swift.class/toonerelationshipkeys
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/toonerelationshipkeys
kind: property
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# toOneRelationshipKeys

*Instance Property*

The keys for the to-one relationship properties of the receiver, if any.

**Availability:** Mac Catalyst, macOS

```swift
var toOneRelationshipKeys: [String] { get }
```

## See Also

### Working with Class Descriptions

- [`attributeKeys`](attributekeys.md) — An array of `NSString` objects containing the names of immutable values that instances of the receiver’s class contain.
- [`classDescription`](classdescription.md) — An object containing information about the attributes and relationships of the receiver’s class.
- [`inverse(forRelationshipKey:)`](inverse(forrelationshipkey_)~1fc059.md) — For a given key that defines the name of the relationship from the receiver’s class to another class, returns the name of the relationship from the other class to the receiver’s class.
- [`toManyRelationshipKeys`](tomanyrelationshipkeys.md) — An array containing the keys for the to-many relationship properties of the receiver.
