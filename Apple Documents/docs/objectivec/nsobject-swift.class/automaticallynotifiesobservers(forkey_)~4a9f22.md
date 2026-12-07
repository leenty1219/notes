---
title: "automaticallyNotifiesObservers(forKey:)"
path: /documentation/objectivec/nsobject-swift.class/automaticallynotifiesobservers(forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/automaticallynotifiesobservers(forkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# automaticallyNotifiesObservers(forKey:)

*Type Method*

Returns a Boolean value that indicates whether the observed object supports automatic key-value observation for the given key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func automaticallyNotifiesObservers(forKey key: String) -> Bool
```

## Return Value

[`YES`](../yes.md) if the key-value observing machinery should automatically invoke [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md)/[`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) and [`willChange(_:valuesAt:forKey:)`](willchange(__valuesat_forkey_)~a9aa2b.md)/[`didChange(_:valuesAt:forKey:)`](didchange(__valuesat_forkey_)~5bde18.md) whenever instances of the class receive key-value coding messages for the `key`, or mutating key-value-coding-compliant methods for the `key` are invoked; otherwise [`NO`](../no.md).

## Discussion

The default implementation returns [`YES`](../yes.md). Starting in OS X 10.5, the default implementation of this method searches the receiving class for a method whose name matches the pattern `+automaticallyNotifiesObserversOf<Key>`, and returns the result of invoking that method if it is found. Any found methods must return `BOOL`. If no such method is found [`YES`](../yes.md) is returned.

## See Also

### Observing Customization

- [`keyPathsForValuesAffectingValue(forKey:)`](keypathsforvaluesaffectingvalue(forkey_)~3a1513.md) — Returns a set of key paths for properties whose values affect the value of the specified key.
- [`NSKeyValueObservingCustomization`](../../foundation/nskeyvalueobservingcustomization.md) — Conforming to NSKeyValueObservingCustomization is not required to use Key-Value Observing. Provide an implementation of these functions if you need to disable auto-notifying for a key, or add dependent keys
- [`observationInfo`](observationinfo.md) — Returns a pointer that identifies information about all of the observers that are registered with the observed object.
