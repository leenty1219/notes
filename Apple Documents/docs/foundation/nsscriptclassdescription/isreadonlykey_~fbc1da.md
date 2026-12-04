---
title: "isReadOnlyKey:"
path: /documentation/foundation/nsscriptclassdescription/isreadonlykey:
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/isreadonlykey:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.5)"
---

# isReadOnlyKey:

*Instance Method*

Returns a Boolean value indicating whether a specified property in the receiver is read-only.

**Availability:** macOS 10.0+ (deprecated 10.5)

```occ
- (BOOL) isReadOnlyKey:(NSString *) key;
```

## Parameters

- `key`: The identifying key for a property of the receiver.

## Return Value

[`true`](../../swift/true.md) if the property specified by `key` exists in the receiver or in the `NSScriptClassDescription` for any superclass, and is read only; otherwise, [`false`](../../swift/false.md).

## Discussion

This method could return [`false`](../../swift/false.md) either because `key` is unrecognized or because writing to the property is not supported. Use [`hasWritableProperty(forKey:)`](haswritableproperty(forkey_)~b24114.md) instead.

## See Also

### Getting attribute and relationship information

- [`hasOrderedToManyRelationship(forKey:)`](hasorderedtomanyrelationship(forkey_)~955696.md) — Returns a Boolean value indicating whether the described class has an ordered to-many relationship identified by the specified key.
- [`hasProperty(forKey:)`](hasproperty(forkey_)~3f726e.md) — Returns a Boolean value indicating whether the described class has a property identified by the specified key.
- [`hasReadableProperty(forKey:)`](hasreadableproperty(forkey_)~71cc61.md) — Returns a Boolean value indicating whether the described class has a readable property identified by the specified key.
- [`hasWritableProperty(forKey:)`](haswritableproperty(forkey_)~b24114.md) — Returns a Boolean value indicating whether the described class has a writable property identified by the specified key.
- [`key(withAppleEventCode:)`](key(withappleeventcode_)~cc2a6b.md) — Given an Apple event code that identifies a property or element class, returns the key for the corresponding attribute, one-to-one relationship, or one-to-many relationship.
- [`type(forKey:)`](type(forkey_)~6101bd.md) — Returns the name of the declared type of the attribute or relationship identified by the passed key.
