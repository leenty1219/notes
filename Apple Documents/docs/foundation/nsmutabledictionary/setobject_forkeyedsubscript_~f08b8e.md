---
title: "setObject:forKeyedSubscript:"
path: /documentation/foundation/nsmutabledictionary/setobject:forkeyedsubscript:
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/setobject:forkeyedsubscript:
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setObject:forKeyedSubscript:

*Instance Method*

Adds a given key-value pair to the dictionary.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (void) setObject:(ObjectType) obj forKeyedSubscript:(id<NSCopying>) key;
```

## Parameters

- `obj`: The value for `key`. A strong reference to the object is maintained by the dictionary.

  Passing `nil` will cause any object corresponding to `key` to be removed from the dictionary.
- `key`: The key for `obj`. The key is copied (using [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md); keys must conform to the `NSCopying` protocol). If `key` already exists in the dictionary, `anObject` takes its place.

  > **Important**
>
>  Raises an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) if `key` is `nil`.

## Discussion

This method has the same behavior as the [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) method.

You shouldn’t need to call this method directly. Instead, this method is called when setting an object for a key using subscripting.

```objc
id value = @"someValue";
mutableDictionary[@"someKey"] = value;
```

## See Also

### Related Documentation

- [`removeObject(forKey:)`](removeobject(forkey_)~26fb62.md) — Removes a given key and its associated value from the dictionary.
- [`subscript(_:)`](../nsdictionary/subscript(__)-52n56~f9cfd7.md) — Returns the value associated with a given key.

### Adding Entries to a Mutable Dictionary

- [`setObject(_:forKey:)`](setobject(__forkey_)~4e79f7.md) — Adds a given key-value pair to the dictionary.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Adds a given key-value pair to the dictionary.
- [`addEntries(from:)`](addentries(from_)~9a040f.md) — Adds to the receiving dictionary the entries from another dictionary.
- [`setDictionary(_:)`](setdictionary(__)~9d289b.md) — Sets the contents of the receiving dictionary to entries in a given dictionary.
