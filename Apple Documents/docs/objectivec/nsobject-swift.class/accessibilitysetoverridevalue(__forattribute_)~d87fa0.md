---
title: "accessibilitySetOverrideValue(_:forAttribute:)"
path: /documentation/objectivec/nsobject-swift.class/accessibilitysetoverridevalue(_:forattribute:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilitysetoverridevalue(_:forattribute:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.1+ (deprecated 10.10)"
---

# accessibilitySetOverrideValue(_:forAttribute:)

*Instance Method*

Overrides the specified attribute in the receiver or adds it if it does not exist, and sets its value to the specified value.

**Availability:** macOS 10.1+ (deprecated 10.10)

```swift
func accessibilitySetOverrideValue(_ value: Any?, forAttribute attribute: NSAccessibility.Attribute) -> Bool
```

## Parameters

- `value`: The attribute value to be set.
- `attribute`: The name of the attribute. See [NSAccessibility](../../appkit/nsaccessibility.md) constants for lists of attribute names.

## Return Value

[`YES`](../yes.md) if the override was successful; otherwise, [`NO`](../no.md).

## Discussion

This method is for changing the set of attributes on an instance, as an alternative to subclassing.

This method works only on objects whose class already implements the `NSAccessibility` protocol. If the specified attribute is already supported by the object, the value specified by this method wins.

If the specified attribute does not exist, it is created outside the `NSAccessibility` protocol, so `accessibilityAttributeNames` still returns the old list, which does not contain the new attribute. Likewise, `accessibilityAttributeValue` does not return attributes created by the override process nor does it return their overridden values.

The values of overridden attributes are not settable by accessibility clients.

If you need to undo the effect of using this method, call it again, passing `nil` for the value.

Ensure that you invoke this method on the actual object that represents the user interface element. For example, for `NSButton`, use the underlying `NSButtonCell` object. `NSButton` itself is ignored by accessibility.

This method works only on an object representing a single user interface element. So, for example, you cannot use it when a single object represents multiple user interface elements, as with `NSSegmentedCell`, which has only a single object but provides user interface elements for each segment.

## See Also

### Deprecated Methods

- [`accessibilityAttributeNames()`](accessibilityattributenames().md) — Returns an array of attribute names supported by the receiver. *(deprecated)*
- [`accessibilityAttributeValue(_:)`](accessibilityattributevalue(__)~a5d654.md) — Returns the value of the specified attribute in the receiver. *(deprecated)*
- [`accessibilityAttributeValue(_:forParameter:)`](accessibilityattributevalue(__forparameter_)~02656c.md) — Returns the value of the receiver’s parameterized attribute corresponding to the specified attribute name and parameter. *(deprecated)*
- [`accessibilityActionDescription(_:)`](accessibilityactiondescription(__)~78337e.md) — Returns a localized description of the specified action. *(deprecated)*
- [`accessibilityActionNames()`](accessibilityactionnames().md) — Returns an array of action names supported by the accessibility element. *(deprecated)*
- [`accessibilityArrayAttributeCount(_:)`](accessibilityarrayattributecount(__)~c8e341.md) — Returns the count of the specified accessibility array attribute. *(deprecated)*
- [`accessibilityArrayAttributeValues(_:index:maxCount:)`](accessibilityarrayattributevalues(__index_maxcount_)~1b64ae.md) — Returns a subarray of values of an accessibility array attribute. *(deprecated)*
- [`accessibilityIndex(ofChild:)`](accessibilityindex(ofchild_)~9d074b.md) — Returns the index of the specified accessibility child in the parent. *(deprecated)*
- [`accessibilityIsAttributeSettable(_:)`](accessibilityisattributesettable(__)~ee8df6.md) — Returns a Boolean value that indicates whether the value for the specified attribute in the receiver can be set. *(deprecated)*
- [`accessibilityIsIgnored()`](accessibilityisignored().md) — Returns a Boolean value indicating whether the receiver should be ignored in the parent-child accessibility hierarchy. *(deprecated)*
- [`accessibilityParameterizedAttributeNames()`](accessibilityparameterizedattributenames().md) — Returns a list of parameterized attribute names supported by the receiver. *(deprecated)*
- [`accessibilityPerformAction(_:)`](accessibilityperformaction(__)~9886d4.md) — Performs the action associated with the specified action. *(deprecated)*
- [`accessibilitySetValue(_:forAttribute:)`](accessibilitysetvalue(__forattribute_)~aecdda.md) — Sets the value of the specified attribute in the receiver to the specified value. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
