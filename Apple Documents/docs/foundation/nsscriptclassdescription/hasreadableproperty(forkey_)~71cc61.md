---
title: "hasReadableProperty(forKey:)"
path: /documentation/foundation/nsscriptclassdescription/hasreadableproperty(forkey:)
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/hasreadableproperty(forkey:)
kind: method
module: Foundation
platforms: "macOS 10.5+"
---

# hasReadableProperty(forKey:)

*Instance Method*

Returns a Boolean value indicating whether the described class has a readable property identified by the specified key.

**Availability:** macOS 10.5+

```swift
func hasReadableProperty(forKey key: String) -> Bool
```

## Parameters

- `key`: The identifying key for a property of the receiver.

## Return Value

[`true`](../../swift/true.md) if the described class has a readable property identified by the specified key; otherwise, [`false`](../../swift/false.md).

## Discussion

To determine if a property is read-only, invoke [`hasWritableProperty(forKey:)`](haswritableproperty(forkey_)~b24114.md)/

## See Also

### Getting attribute and relationship information

- [`hasOrderedToManyRelationship(forKey:)`](hasorderedtomanyrelationship(forkey_)~955696.md) — Returns a Boolean value indicating whether the described class has an ordered to-many relationship identified by the specified key.
- [`hasProperty(forKey:)`](hasproperty(forkey_)~3f726e.md) — Returns a Boolean value indicating whether the described class has a property identified by the specified key.
- [`hasWritableProperty(forKey:)`](haswritableproperty(forkey_)~b24114.md) — Returns a Boolean value indicating whether the described class has a writable property identified by the specified key.
- [`key(withAppleEventCode:)`](key(withappleeventcode_)~cc2a6b.md) — Given an Apple event code that identifies a property or element class, returns the key for the corresponding attribute, one-to-one relationship, or one-to-many relationship.
- [`type(forKey:)`](type(forkey_)~6101bd.md) — Returns the name of the declared type of the attribute or relationship identified by the passed key.
