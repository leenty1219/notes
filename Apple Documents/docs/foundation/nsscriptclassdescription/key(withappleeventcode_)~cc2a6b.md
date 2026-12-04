---
title: "key(withAppleEventCode:)"
path: /documentation/foundation/nsscriptclassdescription/key(withappleeventcode:)
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/key(withappleeventcode:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# key(withAppleEventCode:)

*Instance Method*

Given an Apple event code that identifies a property or element class, returns the key for the corresponding attribute, one-to-one relationship, or one-to-many relationship.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func key(withAppleEventCode appleEventCode: FourCharCode) -> String?
```

## Parameters

- `appleEventCode`: An Apple event code that identifies a property or element class.

## Return Value

The key that corresponds to the property or element class identified by `appleEventCode` in the receiver or, if none exists, in a class description in the receiver’s superclasses. The four-character Apple event code associated with the attribute or relationship identified by `key` Returns `0` if no such attribute or relationship is found. Returns `nil` if it cannot find any such attribute or relationship.

## See Also

### Getting attribute and relationship information

- [`hasOrderedToManyRelationship(forKey:)`](hasorderedtomanyrelationship(forkey_)~955696.md) — Returns a Boolean value indicating whether the described class has an ordered to-many relationship identified by the specified key.
- [`hasProperty(forKey:)`](hasproperty(forkey_)~3f726e.md) — Returns a Boolean value indicating whether the described class has a property identified by the specified key.
- [`hasReadableProperty(forKey:)`](hasreadableproperty(forkey_)~71cc61.md) — Returns a Boolean value indicating whether the described class has a readable property identified by the specified key.
- [`hasWritableProperty(forKey:)`](haswritableproperty(forkey_)~b24114.md) — Returns a Boolean value indicating whether the described class has a writable property identified by the specified key.
- [`type(forKey:)`](type(forkey_)~6101bd.md) — Returns the name of the declared type of the attribute or relationship identified by the passed key.
