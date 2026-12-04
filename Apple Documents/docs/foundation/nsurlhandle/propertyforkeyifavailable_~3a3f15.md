---
title: "propertyForKeyIfAvailable:"
path: /documentation/foundation/nsurlhandle/propertyforkeyifavailable:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/propertyforkeyifavailable:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# propertyForKeyIfAvailable:

*Instance Method*

Returns the property for the specified key only if the value is already available; that is, the client doesn’t need to do any work.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (id) propertyForKeyIfAvailable:(NSString *) propertyKey;
```

## Parameters

- `propertyKey`: The key of the desired property.

## Return Value

The value associated with `propertyKey`. Returns `nil` if there is no such key or if the client would have to do work to fetch the property.

## See Also

### Setting and getting resource properties

- [`propertyForKey:`](propertyforkey_~f6ee8f.md) — Returns the property for the specified key. *(deprecated)*
- [`writeProperty:forKey:`](writeproperty_forkey_~577f2d.md) — Sets the property of the receiver’s resource for a specified key to the specified value. *(deprecated)*
