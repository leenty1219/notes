---
title: "finalize()"
path: /documentation/objectivec/nsobject-swift.class/finalize()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/finalize()
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# finalize()

*Instance Method*

The garbage collector invokes this method on the receiver before disposing of the memory it uses.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func finalize()
```

## Discussion

The garbage collector invokes this method on the receiver before disposing of the memory it uses. When garbage collection is enabled, this method is invoked instead of `dealloc`.

You can override this method to relinquish resources the receiver has obtained, as shown in the following example:

```objc
- (void)finalize {
    if (log_file != NULL) {
        fclose(log_file);
        log_file = NULL;
    }
    [super finalize];
}
```

Typically, however, you are encouraged to relinquish resources prior to finalization if at all possible. For more details, see Implementing a finalize Method.

### Special Considerations

It is an error to store `self` into a new or existing live object (colloquially known as “resurrection”), which implies that this method will be called only once. However, the receiver may be messaged after finalization by other objects also being finalized at this time, so your override should guard against future use of resources that have been reclaimed, as shown by the `log_file = NULL` statement in the example. The `finalize` method itself will never be invoked more than once for a given object.

> **Important**
>
>  `finalize` methods must be thread-safe.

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
- [`accessibilitySetOverrideValue(_:forAttribute:)`](accessibilitysetoverridevalue(__forattribute_)~d87fa0.md) — Overrides the specified attribute in the receiver or adds it if it does not exist, and sets its value to the specified value. *(deprecated)*
- [`accessibilitySetValue(_:forAttribute:)`](accessibilitysetvalue(__forattribute_)~aecdda.md) — Sets the value of the specified attribute in the receiver to the specified value. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
