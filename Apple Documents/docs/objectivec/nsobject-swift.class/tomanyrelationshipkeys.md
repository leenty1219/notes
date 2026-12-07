---
title: "toManyRelationshipKeys"
path: /documentation/objectivec/nsobject-swift.class/tomanyrelationshipkeys
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/tomanyrelationshipkeys
kind: property
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# toManyRelationshipKeys

*Instance Property*

An array containing the keys for the to-many relationship properties of the receiver.

**Availability:** Mac Catalyst, macOS

```swift
var toManyRelationshipKeys: [String] { get }
```

## See Also

### Working with Class Descriptions

- [`attributeKeys`](attributekeys.md) — An array of `NSString` objects containing the names of immutable values that instances of the receiver’s class contain.
- [`classDescription`](classdescription.md) — An object containing information about the attributes and relationships of the receiver’s class.
- [`inverse(forRelationshipKey:)`](inverse(forrelationshipkey_)~1fc059.md) — For a given key that defines the name of the relationship from the receiver’s class to another class, returns the name of the relationship from the other class to the receiver’s class.
- [`toOneRelationshipKeys`](toonerelationshipkeys.md) — The keys for the to-one relationship properties of the receiver, if any.
