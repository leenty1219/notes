---
title: "setObject(_:forKey:)"
path: /documentation/foundation/nsmutabledictionary/setobject(_:forkey:)
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/setobject(_:forkey:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setObject(_:forKey:)

*Instance Method*

Adds a given key-value pair to the dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setObject(_ anObject: Any, forKey aKey: any NSCopying)
```

## Parameters

- `anObject`: The value for `aKey`. A strong reference to the object is maintained by the dictionary.

  > **Important**
>
>  Raises an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) if `anObject` is `nil`. If you need to represent a `nil` value in the dictionary, use [`NSNull`](../nsnull.md).
- `aKey`: The key for `value`. The key is copied (using [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md); keys must conform to the `NSCopying` protocol). If `aKey` already exists in the dictionary, `anObject` takes its place.

  > **Important**
>
>  Raises an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) if `aKey` is `nil`.

## See Also

### Related Documentation

- [`removeObject(forKey:)`](removeobject(forkey_)~26fb62.md) — Removes a given key and its associated value from the dictionary.

### Adding Entries to a Mutable Dictionary

- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Adds a given key-value pair to the dictionary.
- [`addEntries(from:)`](addentries(from_)~9a040f.md) — Adds to the receiving dictionary the entries from another dictionary.
- [`setDictionary(_:)`](setdictionary(__)~9d289b.md) — Sets the contents of the receiving dictionary to entries in a given dictionary.
