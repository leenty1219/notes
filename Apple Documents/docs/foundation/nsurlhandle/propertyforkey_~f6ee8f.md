---
title: "propertyForKey:"
path: /documentation/foundation/nsurlhandle/propertyforkey:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/propertyforkey:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# propertyForKey:

*Instance Method*

Returns the property for the specified key.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (id) propertyForKey:(NSString *) propertyKey;
```

## Parameters

- `propertyKey`: The key of the desired property.

## Return Value

The value associated with `propertyKey`. Returns `nil` if there is no such key.

## Discussion

Subclasses of NSURLHandle must override this method.

## See Also

### Setting and getting resource properties

- [`propertyForKeyIfAvailable:`](propertyforkeyifavailable_~3a3f15.md) — Returns the property for the specified key only if the value is already available; that is, the client doesn’t need to do any work. *(deprecated)*
- [`writeProperty:forKey:`](writeproperty_forkey_~577f2d.md) — Sets the property of the receiver’s resource for a specified key to the specified value. *(deprecated)*
