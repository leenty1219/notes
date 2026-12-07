---
title: "Deprecated Symbols"
path: /documentation/objectivec/deprecated-symbols
url: https://developer.apple.com/documentation/objectivec/deprecated-symbols
kind: collectionGroup
module: Objective-C Runtime
---

# Deprecated Symbols

*API Collection*

Review symbols that are no longer supported and find the replacements to use instead.

## Topics

### Deprecated Class Methods

- [`defaultPlaceholder(for:with:)`](nsobject-swift.class/defaultplaceholder(for_with_)~f25520.md) — Returns an object that will be used as the placeholder for the `binding`, when a key value coding compliant property of an instance of the receiving class returns the value specified by `marker`, and no other placeholder has been specified. *(deprecated)*
- [`setDefaultPlaceholder(_:for:with:)`](nsobject-swift.class/setdefaultplaceholder(__for_with_)~880a70.md) — Sets `placeholder` as the default placeholder for the `binding`, when a key value coding compliant property of an instance of the receiving class returns the value specified by `marker`, and no other placeholder has been specified. *(deprecated)*
- [`useStoredAccessor()`](nsobject-swift.class/usestoredaccessor().md) — Returns `true` if the stored value methods [`storedValue(forKey:)`](nsobject-swift.class/storedvalue(forkey_)~c5b3a1.md) and [`takeStoredValue(_:forKey:)`](nsobject-swift.class/takestoredvalue(__forkey_)~d7edf0.md) should use private acc... *(deprecated)*

### Deprecated Methods

- [`accessibilityAttributeNames()`](nsobject-swift.class/accessibilityattributenames().md) — Returns an array of attribute names supported by the receiver. *(deprecated)*
- [`accessibilityAttributeValue(_:)`](nsobject-swift.class/accessibilityattributevalue(__)~a5d654.md) — Returns the value of the specified attribute in the receiver. *(deprecated)*
- [`accessibilityAttributeValue(_:forParameter:)`](nsobject-swift.class/accessibilityattributevalue(__forparameter_)~02656c.md) — Returns the value of the receiver’s parameterized attribute corresponding to the specified attribute name and parameter. *(deprecated)*
- [`accessibilityActionDescription(_:)`](nsobject-swift.class/accessibilityactiondescription(__)~78337e.md) — Returns a localized description of the specified action. *(deprecated)*
- [`accessibilityActionNames()`](nsobject-swift.class/accessibilityactionnames().md) — Returns an array of action names supported by the accessibility element. *(deprecated)*
- [`accessibilityArrayAttributeCount(_:)`](nsobject-swift.class/accessibilityarrayattributecount(__)~c8e341.md) — Returns the count of the specified accessibility array attribute. *(deprecated)*
- [`accessibilityArrayAttributeValues(_:index:maxCount:)`](nsobject-swift.class/accessibilityarrayattributevalues(__index_maxcount_)~1b64ae.md) — Returns a subarray of values of an accessibility array attribute. *(deprecated)*
- [`accessibilityIndex(ofChild:)`](nsobject-swift.class/accessibilityindex(ofchild_)~9d074b.md) — Returns the index of the specified accessibility child in the parent. *(deprecated)*
- [`accessibilityIsAttributeSettable(_:)`](nsobject-swift.class/accessibilityisattributesettable(__)~ee8df6.md) — Returns a Boolean value that indicates whether the value for the specified attribute in the receiver can be set. *(deprecated)*
- [`accessibilityIsIgnored()`](nsobject-swift.class/accessibilityisignored().md) — Returns a Boolean value indicating whether the receiver should be ignored in the parent-child accessibility hierarchy. *(deprecated)*
- [`accessibilityParameterizedAttributeNames()`](nsobject-swift.class/accessibilityparameterizedattributenames().md) — Returns a list of parameterized attribute names supported by the receiver. *(deprecated)*
- [`accessibilityPerformAction(_:)`](nsobject-swift.class/accessibilityperformaction(__)~9886d4.md) — Performs the action associated with the specified action. *(deprecated)*
- [`accessibilitySetOverrideValue(_:forAttribute:)`](nsobject-swift.class/accessibilitysetoverridevalue(__forattribute_)~d87fa0.md) — Overrides the specified attribute in the receiver or adds it if it does not exist, and sets its value to the specified value. *(deprecated)*
- [`accessibilitySetValue(_:forAttribute:)`](nsobject-swift.class/accessibilitysetvalue(__forattribute_)~aecdda.md) — Sets the value of the specified attribute in the receiver to the specified value. *(deprecated)*
- [`fileManager(_:shouldProceedAfterError:)`](nsobject-swift.class/filemanager(__shouldproceedaftererror_)~d78daa.md) — An `NSFileManager` object sends this message to its handler for each error it encounters when copying, moving, removing, or linking files or directories. *(deprecated)*
- [`fileManager(_:willProcessPath:)`](nsobject-swift.class/filemanager(__willprocesspath_)~4d21a0.md) — An `NSFileManager` object sends this message to a handler immediately before attempting to move, copy, rename, or delete, or before attempting to link to a given path. *(deprecated)*
- [`finalize()`](nsobject-swift.class/finalize().md) — The garbage collector invokes this method on the receiver before disposing of the memory it uses. *(deprecated)*
- [`fontManager(_:willIncludeFont:)`](nsobject-swift.class/fontmanager(__willincludefont_)~cf2659.md) — Requests permission from the Font panel delegate to display the given font name in the Font panel. *(deprecated)*
- [`namesOfPromisedFilesDropped(atDestination:)`](nsobject-swift.class/namesofpromisedfilesdropped(atdestination_)~797b19.md) — Returns the names of the files that the receiver promises to create at a specified location. *(deprecated)*
- [`storedValue(forKey:)`](nsobject-swift.class/storedvalue(forkey_)~c5b3a1.md) — Returns the property identified by a given key. *(deprecated)*
- [`textStorageDidProcessEditing(_:)`](nsobject-swift.class/textstoragedidprocessediting(__)~144a65.md) *(deprecated)*
- [`textStorageWillProcessEditing(_:)`](nsobject-swift.class/textstoragewillprocessediting(__)~09e309.md) *(deprecated)*
- [`takeStoredValue(_:forKey:)`](nsobject-swift.class/takestoredvalue(__forkey_)~d7edf0.md) — Sets the value of the property identified by a given key. *(deprecated)*
- [`takeValue(_:forKey:)`](nsobject-swift.class/takevalue(__forkey_)~2f769b.md) — Sets the value for the property identified by `key` to `value`. *(deprecated)*
- [`takeValue(_:forKeyPath:)`](nsobject-swift.class/takevalue(__forkeypath_)~2abbbd.md) — Sets the value for the property identified by `keyPath` to `value`. *(deprecated)*
- [`takeValues(from:)`](nsobject-swift.class/takevalues(from_)~09a370.md) — Sets properties of the receiver with values from a given dictionary, using its keys to identify the properties *(deprecated)*
- [`unableToSetNil(forKey:)`](nsobject-swift.class/unabletosetnil(forkey_)~ec4e26.md) — Invoked if `key` is represented by a scalar attribute. *(deprecated)*
- [`values(forKeys:)`](nsobject-swift.class/values(forkeys_)~fa5975.md) — Returns a dictionary containing as keys the property names in `keys`, with corresponding values being the corresponding property values. *(deprecated)*
- [`workflowController(_:didError:)`](../automator/amworkflowcontrollerdelegate/workflowcontroller(__diderror_)~7237e4.md) — Notifies the delegate when the workflow encounters an error.
- [`workflowController(_:didRun:)`](../automator/amworkflowcontrollerdelegate/workflowcontroller(__didrun_)~24bb8b.md) — Notifies the delegate when the specified action finishes running.
- [`workflowController(_:willRun:)`](../automator/amworkflowcontrollerdelegate/workflowcontroller(__willrun_)~f655ed.md) — Notifies the delegate when the specified action is about to run.
- [`workflowControllerDidRun(_:)`](../automator/amworkflowcontrollerdelegate/workflowcontrollerdidrun(__)~7ad735.md) — Notifies the delegate when the workflow controller object finishes running.
- [`workflowControllerDidStop(_:)`](../automator/amworkflowcontrollerdelegate/workflowcontrollerdidstop(__)~6fb3fc.md) — Tells the delegate that the workflow controller object has stopped.
- [`workflowControllerWillRun(_:)`](../automator/amworkflowcontrollerdelegate/workflowcontrollerwillrun(__)~cdb529.md) — Notifies the delegate when the workflow controller object is about to run.
- [`workflowControllerWillStop(_:)`](../automator/amworkflowcontrollerdelegate/workflowcontrollerwillstop(__)~67e5f4.md) — Tells the delegate that the workflow controller object is about to stop.
