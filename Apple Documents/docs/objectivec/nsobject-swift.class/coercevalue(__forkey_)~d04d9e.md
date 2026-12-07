---
title: "coerceValue(_:forKey:)"
path: /documentation/objectivec/nsobject-swift.class/coercevalue(_:forkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/coercevalue(_:forkey:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# coerceValue(_:forKey:)

*Instance Method*

Uses type info from the class description and `NSScriptCoercionHandler` to attempt to convert `value` for `key` to the proper type, if necessary.

**Availability:** Mac Catalyst, macOS

```swift
func coerceValue(_ value: Any?, forKey key: String) -> Any?
```

## Discussion

The method `coerceValueFor<Key>:` is used if it exists.
