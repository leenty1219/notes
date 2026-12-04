---
title: "type(forKey:)"
path: /documentation/foundation/nsscriptclassdescription/type(forkey:)
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/type(forkey:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# type(forKey:)

*Instance Method*

Returns the name of the declared type of the attribute or relationship identified by the passed key.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func type(forKey key: String) -> String?
```

## Parameters

- `key`: The identifying key for an attribute, one-to-one relationship, or one-to-many relationship of the receiver.

## Return Value

The name of the declared type of the attribute or relationship identified by `key`; for example, “NSString”. Searches in the receiver first, then in any superclass. Returns `nil` if no match is found.

## See Also

### Getting attribute and relationship information

- [`hasOrderedToManyRelationship(forKey:)`](hasorderedtomanyrelationship(forkey_)~955696.md) — Returns a Boolean value indicating whether the described class has an ordered to-many relationship identified by the specified key.
- [`hasProperty(forKey:)`](hasproperty(forkey_)~3f726e.md) — Returns a Boolean value indicating whether the described class has a property identified by the specified key.
- [`hasReadableProperty(forKey:)`](hasreadableproperty(forkey_)~71cc61.md) — Returns a Boolean value indicating whether the described class has a readable property identified by the specified key.
- [`hasWritableProperty(forKey:)`](haswritableproperty(forkey_)~b24114.md) — Returns a Boolean value indicating whether the described class has a writable property identified by the specified key.
- [`key(withAppleEventCode:)`](key(withappleeventcode_)~cc2a6b.md) — Given an Apple event code that identifies a property or element class, returns the key for the corresponding attribute, one-to-one relationship, or one-to-many relationship.
