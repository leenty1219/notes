---
title: "setKeys:triggerChangeNotificationsForDependentKey:"
path: /documentation/objectivec/nsobject-swift.class/setkeys:triggerchangenotificationsfordependentkey:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/setkeys:triggerchangenotificationsfordependentkey:
kind: method
module: Objective-C Runtime
platforms: "macOS 10.0+ (deprecated 10.5)"
---

# setKeys:triggerChangeNotificationsForDependentKey:

*Type Method*

Configures the observed object to post change notifications for a given property if any of the properties specified in a given array changes.

**Availability:** macOS 10.0+ (deprecated 10.5)

```occ
+ (void) setKeys:(NSArray *) keys triggerChangeNotificationsForDependentKey:(NSString *) dependentKey;
```

## Parameters

- `keys`: The names of the properties upon which the value of the property identified by `dependentKey` depends.
- `dependentKey`: The name of a property whose value depends on the properties specified by `keys`.

## Discussion

Invocations of will- and did-change KVO notification methods for any key in `keys` automatically invokes the corresponding change notification methods for `dependentKey`. The observed object does not receive `willChange` or `didChange` messages to generate the notifications.

Dependencies should be registered before any instances of the receiving class are created, so you typically invoke this method in a class’s [`initialize()`](initialize().md) method, as illustrated in the following example.

```objc
+ (void)initialize {
    [self setKeys:@[@"firstName", @"lastName"] triggerChangeNotificationsForDependentKey:@"fullName"];
}
```

## See Also

### Deprecated Class Methods

- [`defaultPlaceholder(for:with:)`](defaultplaceholder(for_with_)~f25520.md) — Returns an object that will be used as the placeholder for the `binding`, when a key value coding compliant property of an instance of the receiving class returns the value specified by `marker`, and no other placeholder has been specified. *(deprecated)*
- [`setDefaultPlaceholder(_:for:with:)`](setdefaultplaceholder(__for_with_)~880a70.md) — Sets `placeholder` as the default placeholder for the `binding`, when a key value coding compliant property of an instance of the receiving class returns the value specified by `marker`, and no other placeholder has been specified. *(deprecated)*
- [`useStoredAccessor()`](usestoredaccessor().md) — Returns `true` if the stored value methods [`storedValue(forKey:)`](storedvalue(forkey_)~c5b3a1.md) and [`takeStoredValue(_:forKey:)`](takestoredvalue(__forkey_)~d7edf0.md) should use private accessor methods in preference to public acce... *(deprecated)*
