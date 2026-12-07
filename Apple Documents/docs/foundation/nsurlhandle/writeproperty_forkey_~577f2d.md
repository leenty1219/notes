---
title: "writeProperty:forKey:"
path: /documentation/foundation/nsurlhandle/writeproperty:forkey:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/writeproperty:forkey:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# writeProperty:forKey:

*Instance Method*

Sets the property of the receiver’s resource for a specified key to the specified value.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (BOOL) writeProperty:(id) propertyValue forKey:(NSString *) propertyKey;
```

## Parameters

- `propertyValue`: The new value for the property.
- `propertyKey`: The key of the desired property.

## Return Value

[`true`](../../swift/true.md) if the modification was successful, [`false`](../../swift/false.md) otherwise.

## Discussion

Must be overridden by subclasses.

## See Also

### Setting and getting resource properties

- [`propertyForKey:`](propertyforkey_~f6ee8f.md) — Returns the property for the specified key. *(deprecated)*
- [`propertyForKeyIfAvailable:`](propertyforkeyifavailable_~3a3f15.md) — Returns the property for the specified key only if the value is already available; that is, the client doesn’t need to do any work. *(deprecated)*
