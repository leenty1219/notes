---
title: "accessibilityIsIgnored()"
path: /documentation/objectivec/nsobject-swift.class/accessibilityisignored()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityisignored()
kind: method
module: Objective-C Runtime
platforms: "macOS 10.1+ (deprecated 10.10)"
---

# accessibilityIsIgnored()

*Instance Method*

Returns a Boolean value indicating whether the receiver should be ignored in the parent-child accessibility hierarchy.

**Availability:** macOS 10.1+ (deprecated 10.10)

```swift
func accessibilityIsIgnored() -> Bool
```

## Return Value

[`YES`](../yes.md) if the receiver should be ignored; otherwise, [`NO`](../no.md).

## Discussion

When asking for an object’s children, do not include ignored children; instead, replace the ignored children with their own unignored children. The same applies when asking for an object’s parent: skip the ignored parent and treat the first unignored ancestor as the real parent.  Likewise, when a hit-test or focus test is satisfied by an ignored element, use the element’s first unignored ancestor (or descendant in certain cases, such as single-celled controls) instead.

Ignored elements let you provide a simplified version of the view and object ownership hierarchies. Accessibility clients can bypass intermediate objects, letting users access the real user interface objects more quickly. For example, `NSControl` objects are ignored when they are single-celled; the visible parent-child relationship is between the control’s parent (or a higher ancestor if the parent is ignored, too) and the control’s cell.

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
- [`accessibilityParameterizedAttributeNames()`](accessibilityparameterizedattributenames().md) — Returns a list of parameterized attribute names supported by the receiver. *(deprecated)*
- [`accessibilityPerformAction(_:)`](accessibilityperformaction(__)~9886d4.md) — Performs the action associated with the specified action. *(deprecated)*
- [`accessibilitySetOverrideValue(_:forAttribute:)`](accessibilitysetoverridevalue(__forattribute_)~d87fa0.md) — Overrides the specified attribute in the receiver or adds it if it does not exist, and sets its value to the specified value. *(deprecated)*
- [`accessibilitySetValue(_:forAttribute:)`](accessibilitysetvalue(__forattribute_)~aecdda.md) — Sets the value of the specified attribute in the receiver to the specified value. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
