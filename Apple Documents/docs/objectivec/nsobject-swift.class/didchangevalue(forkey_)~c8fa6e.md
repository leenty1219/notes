---
title: "didChangeValue(forKey:)"
path: /documentation/objectivec/nsobject-swift.class/didchangevalue(forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/didchangevalue(forkey:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# didChangeValue(forKey:)

*Instance Method*

Informs the observed object that the value of a given property has changed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func didChangeValue(forKey key: String)
```

## Parameters

- `key`: The name of the property that changed.

## Discussion

Use this method when implementing key-value observer compliance manually to inform the observed object that the value at `key` has just changed. Calls to this method are always paired with a matching call to [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md).

### Special Considerations

You rarely need to override this method in subclasses, but if you do, be sure to call `super`.

## See Also

### Notifying Observers of Changes

- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Informs the observed object that the value of a given property is about to change.
- [`willChange(_:valuesAt:forKey:)`](willchange(__valuesat_forkey_)~a9aa2b.md) — Informs the observed object that the specified change is about to be executed at given indexes for a specified ordered to-many relationship.
- [`didChange(_:valuesAt:forKey:)`](didchange(__valuesat_forkey_)~5bde18.md) — Informs the observed object that the specified change has occurred on the indexes for a specified ordered to-many relationship.
- [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md) — Informs the observed object that the specified change is about to be made to a specified unordered to-many relationship.
- [`didChangeValue(forKey:withSetMutation:using:)`](didchangevalue(forkey_withsetmutation_using_)~4079e4.md) — Informs the observed object that the specified change was made to a specified unordered to-many relationship.
