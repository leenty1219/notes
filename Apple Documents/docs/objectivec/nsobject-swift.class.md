---
title: "NSObject"
path: /documentation/objectivec/nsobject-swift.class
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class
kind: class
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# NSObject

*Class*

The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class NSObject
```

## Topics

### Initializing a Class

- [`initialize()`](nsobject-swift.class/initialize().md) — Initializes the class before it receives its first message.
- [`load()`](nsobject-swift.class/load().md) — Invoked whenever a class or category is added to the Objective-C runtime; implement this method to perform class-specific behavior upon loading.

### Creating, Copying, and Deallocating Objects

- [`init()`](nsobject-swift.class/init().md) — Implemented by subclasses to initialize a new object (the receiver) immediately after memory for it has been allocated.
- [`copy()`](nsobject-swift.class/copy().md) — Returns the object returned by `copy(with:)`.
- [`mutableCopy()`](nsobject-swift.class/mutablecopy().md) — Returns the object returned by `mutableCopy(with:)` where the zone is `nil`.

### Identifying Classes

- [`superclass()`](nsobject-swift.class/superclass().md) — Returns the class object for the receiver’s superclass.
- [`isSubclass(of:)`](nsobject-swift.class/issubclass(of_)~7cf605.md) — Returns a Boolean value that indicates whether the receiving class is a subclass of, or identical to, a given class.

### Testing Class Functionality

- [`instancesRespond(to:)`](nsobject-swift.class/instancesrespond(to_)~58d43d.md) — Returns a Boolean value that indicates whether instances of the receiver are capable of responding to a given selector.

### Testing Protocol Conformance

- [`conforms(to:)`](nsobject-swift.class/conforms(to_)~d68fbd.md) — Returns a Boolean value that indicates whether the target conforms to a given protocol.

### Obtaining Information About Methods

- [`method(for:)`](nsobject-swift.class/method(for_)~5bbb7e.md) — Locates and returns the address of the receiver’s implementation of a method so it can be called as a function.
- [`instanceMethod(for:)`](nsobject-swift.class/instancemethod(for_)~dd97bf.md) — Locates and returns the address of the implementation of the instance method identified by a given selector.

### Describing Objects

- [`description()`](nsobject-swift.class/description().md) — Returns a string that represents the contents of the receiving class.

### Supporting Discardable Content

- [`autoContentAccessingProxy`](nsobject-swift.class/autocontentaccessingproxy.md) — A proxy for the receiving object

### Sending Messages

- [`perform(_:with:afterDelay:)`](nsobject-swift.class/perform(__with_afterdelay_)~beae89.md) — Invokes a method of the receiver on the current thread using the default mode after a delay.
- [`perform(_:with:afterDelay:inModes:)`](nsobject-swift.class/perform(__with_afterdelay_inmodes_)~64f0ed.md) — Invokes a method of the receiver on the current thread using the specified modes after a delay.
- [`performSelector(onMainThread:with:waitUntilDone:)`](nsobject-swift.class/performselector(onmainthread_with_waituntildone_)~420ea6.md) — Invokes a method of the receiver on the main thread using the default mode.
- [`performSelector(onMainThread:with:waitUntilDone:modes:)`](nsobject-swift.class/performselector(onmainthread_with_waituntildone_modes_)~cdae13.md) — Invokes a method of the receiver on the main thread using the specified modes.
- [`perform(_:on:with:waitUntilDone:)`](nsobject-swift.class/perform(__on_with_waituntildone_)~1b07e6.md) — Invokes a method of the receiver on the specified thread using the default mode.
- [`perform(_:on:with:waitUntilDone:modes:)`](nsobject-swift.class/perform(__on_with_waituntildone_modes_)~c934af.md) — Invokes a method of the receiver on the specified thread using the specified modes.
- [`performSelector(inBackground:with:)`](nsobject-swift.class/performselector(inbackground_with_)~6a193b.md) — Invokes a method of the receiver on a new background thread.
- [`cancelPreviousPerformRequests(withTarget:)`](nsobject-swift.class/cancelpreviousperformrequests(withtarget_)~b46f4c.md) — Cancels perform requests previously registered with the [`perform(_:with:afterDelay:)`](nsobject-swift.class/perform(__with_afterdelay_)~beae89.md) instance method.
- [`cancelPreviousPerformRequests(withTarget:selector:object:)`](nsobject-swift.class/cancelpreviousperformrequests(withtarget_selector_object_)~e4aa19.md) — Cancels perform requests previously registered with [`perform(_:with:afterDelay:)`](nsobject-swift.class/perform(__with_afterdelay_)~beae89.md).

### Forwarding Messages

- [`forwardingTarget(for:)`](nsobject-swift.class/forwardingtarget(for_)~b5db91.md) — Returns the object to which unrecognized messages should first be directed.

### Dynamically Resolving Methods

- [`resolveClassMethod(_:)`](nsobject-swift.class/resolveclassmethod(__)~ec0e53.md) — Dynamically provides an implementation for a given selector for a class method.
- [`resolveInstanceMethod(_:)`](nsobject-swift.class/resolveinstancemethod(__)~ee5355.md) — Dynamically provides an implementation for a given selector for an instance method.

### Handling Errors

- [`doesNotRecognizeSelector(_:)`](nsobject-swift.class/doesnotrecognizeselector(__)~9cc6c6.md) — Handles messages the receiver doesn’t recognize.

### Archiving

- [`awakeAfter(using:)`](nsobject-swift.class/awakeafter(using_)~8e42ec.md) — Overridden by subclasses to substitute another object in place of the object that was decoded and subsequently received this message.
- [`classForArchiver`](nsobject-swift.class/classforarchiver.md) — The class to substitute for the receiver’s own class during archiving.
- [`classForCoder`](nsobject-swift.class/classforcoder.md) — Overridden by subclasses to substitute a class other than its own during coding.
- [`classForKeyedArchiver`](nsobject-swift.class/classforkeyedarchiver.md) — Subclasses to substitute a new class for instances during keyed archiving.
- [`classFallbacksForKeyedArchiver()`](nsobject-swift.class/classfallbacksforkeyedarchiver().md) — Overridden to return the names of classes that can be used to decode objects if their class is unavailable.
- [`classForKeyedUnarchiver()`](nsobject-swift.class/classforkeyedunarchiver().md) — Overridden by subclasses to substitute a new class during keyed unarchiving.
- [`replacementObject(for:)`](nsobject-swift.class/replacementobject(for_)-8ih2x~08fca3.md) — Overridden by subclasses to substitute another object for itself during archiving. *(deprecated)*
- [`replacementObject(for:)`](nsobject-swift.class/replacementobject(for_)-2l8ox~1c273a.md) — Overridden by subclasses to substitute another object for itself during encoding.
- [`replacementObject(for:)`](nsobject-swift.class/replacementobject(for_)-60vwc~736ac0.md) — Overridden by subclasses to substitute another object for itself during keyed archiving.
- [`setVersion(_:)`](nsobject-swift.class/setversion(__)~cd7e8a.md) — Sets the receiver’s version number.
- [`version()`](nsobject-swift.class/version().md) — Returns the version number assigned to the class.

### Working with Class Descriptions

- [`attributeKeys`](nsobject-swift.class/attributekeys.md) — An array of `NSString` objects containing the names of immutable values that instances of the receiver’s class contain.
- [`classDescription`](nsobject-swift.class/classdescription.md) — An object containing information about the attributes and relationships of the receiver’s class.
- [`inverse(forRelationshipKey:)`](nsobject-swift.class/inverse(forrelationshipkey_)~1fc059.md) — For a given key that defines the name of the relationship from the receiver’s class to another class, returns the name of the relationship from the other class to the receiver’s class.
- [`toManyRelationshipKeys`](nsobject-swift.class/tomanyrelationshipkeys.md) — An array containing the keys for the to-many relationship properties of the receiver.
- [`toOneRelationshipKeys`](nsobject-swift.class/toonerelationshipkeys.md) — The keys for the to-one relationship properties of the receiver, if any.

### Improving Accessibility

- [UIAccessibility](../uikit/uiaccessibility-protocol.md) — A set of methods that provides accessibility information about views and controls in an app’s user interface.
- [UIAccessibilityContainer](../uikit/uiaccessibilitycontainer.md) — Provide a set of methods that view subclasses use to make subcomponents accessible as separate elements.
- [UIAccessibilityAction](uiaccessibilityaction.md) — A set of methods that accessibility elements can use to support specific actions.
- [UIAccessibilityFocus](uiaccessibilityfocus.md) — An informal protocol that provides a way to determine whether an assistive app, such as VoiceOver, has focus on an accessible element.
- [UIAccessibilityDragging](uiaccessibilitydragging.md) — A pair of properties to allow you to fine-tune how drags and drops are exposed to assistive technologies.

### Improving browser accessibility

- [`browserAccessibilityAttributedValue(in:)`](nsobject-swift.class/browseraccessibilityattributedvalue(in_)~64ac33.md) — Returns the value for this element within the given range, as an attributed string.
- [`browserAccessibilityDeleteTextAtCursor(numberOfCharacters:)`](nsobject-swift.class/browseraccessibilitydeletetextatcursor(numberofcharacters_)~dafda4.md) — Deletes text from the element at the current cursor position.
- [`browserAccessibilityInsertTextAtCursor(text:)`](nsobject-swift.class/browseraccessibilityinserttextatcursor(text_)~83bc86.md) — Inserts text into the element at the current cursor position.
- [`browserAccessibilitySelectedTextRange()`](nsobject-swift.class/browseraccessibilityselectedtextrange().md) — Returns the range of selected text in the element.
- [`browserAccessibilitySetSelectedTextRange(_:)`](nsobject-swift.class/browseraccessibilitysetselectedtextrange(__)~92f637.md) — Updates the element’s selected text.
- [`browserAccessibilityValue(in:)`](nsobject-swift.class/browseraccessibilityvalue(in_)~a034ef.md) — Returns this element’s value in the given range.
- [`browserAccessibilityContainerType`](nsobject-swift.class/browseraccessibilitycontainertype.md) — The kind of container that contains this element.
- [`browserAccessibilityCurrentStatus`](nsobject-swift.class/browseraccessibilitycurrentstatus.md) — A string that’s the element’s value for aria-current.
- [`browserAccessibilityHasDOMFocus`](nsobject-swift.class/browseraccessibilityhasdomfocus.md) — A Boolean value that indicates whether the element has native focus in the browser Document Object Model.
- [`browserAccessibilityIsRequired`](nsobject-swift.class/browseraccessibilityisrequired.md) — A Boolean value that’s the element’s value for aria-required.
- [`browserAccessibilityPressedState`](nsobject-swift.class/browseraccessibilitypressedstate.md) — The element’s value for aria-pressed.
- [`browserAccessibilityRoleDescription`](nsobject-swift.class/browseraccessibilityroledescription.md) — A string that describes the element’s role for assistive technologies.
- [`browserAccessibilitySortDirection`](nsobject-swift.class/browseraccessibilitysortdirection.md) — A string that’s the element’s value for aria-sort.

### Scripting

- [`classCode`](nsobject-swift.class/classcode.md) — The receiver’s Apple event type code, as stored in the `NSScriptClassDescription` object for the object’s class.
- [`className`](nsobject-swift.class/classname.md) — A string containing the name of the class.
- [`copyScriptingValue(_:forKey:withProperties:)`](nsobject-swift.class/copyscriptingvalue(__forkey_withproperties_)~8cf7fe.md) — Creates and returns one or more scripting objects to be inserted into the specified relationship by copying the passed-in value and setting the properties in the copied object or objects.
- [`newScriptingObject(of:forValueForKey:withContentsValue:properties:)`](nsobject-swift.class/newscriptingobject(of_forvalueforkey_withcontentsvalue_properties_)~39b3f5.md) — Creates and returns an instance of a scriptable class, setting its contents and properties, for insertion into the relationship identified by the key.
- [`scriptingProperties`](nsobject-swift.class/scriptingproperties.md) — An `NSString`-keyed dictionary of the receiver’s scriptable properties.
- [`scriptingValue(for:)`](nsobject-swift.class/scriptingvalue(for_)~e88ecf.md) — Given an object specifier, returns the specified object or objects in the receiving container.

### Integrating with Combine

- [`NSObject.KeyValueObservingPublisher`](nsobject-swift.class/keyvalueobservingpublisher.md) — A Combine publisher that produces a new element whenever the observed value changes.

### Key-Value Observing

- [NSKeyValueObserving](nskeyvalueobserving.md) — An informal protocol that objects adopt to be notified of changes to the specified properties of other objects.

### Key-Value Coding

- [NSKeyValueBindingCreation](nskeyvaluebindingcreation.md) — A set of methods that you can use to create and remove bindings between view objects and controllers, or between controllers and model objects.
- [NSKeyValueCoding](nskeyvaluecoding.md) — A mechanism by which you can access the properties of an object indirectly by name or key.
- [NSScriptKeyValueCoding](nsscriptkeyvaluecoding.md) — A collection of methods that provide additional capabilities for working with key-value coding.
- [NSScriptKeyValueCoding Exception Names](nsscriptkeyvaluecoding-exception-names.md) — Exceptions raised by key-value coding methods.

### Interacting with Web Plug-ins

- [WebPlugInContainer](webplugincontainer.md) — `WebPlugInContainer` is an informal protocol that enables a plug-in to send messages to the application.
- [WebPlugIn](webplugin.md) — The `WebPlugIn` informal protocol defines methods that enable interaction between an application using the WebKit framework and any WebKit-based plug-ins it may use.

### Implementing Web Scripting

- [WebScripting](webscripting.md) — `WebScripting` is an informal protocol that defines methods that classes can implement to export their interfaces to a WebScript environment such as JavaScript.

### Supporting Cocoa Scripting

- [NSScriptingComparisonMethods](nsscriptingcomparisonmethods.md) — A collection of methods useful for comparing script objects.

### Customizing accessibility

- [`accessibilityElements`](nsobject-swift.class/accessibilityelements.md) — An array of features of an object that assistive technologies can access.

### Deprecated

- [Deprecated Symbols](deprecated-symbols.md) — Review symbols that are no longer supported and find the replacements to use instead.

### Instance Properties

- [`accessibilityActivateBlock`](nsobject-swift.class/accessibilityactivateblock.md)
- [`accessibilityActivationPoint`](nsobject-swift.class/accessibilityactivationpoint.md)
- [`accessibilityActivationPointBlock`](nsobject-swift.class/accessibilityactivationpointblock.md)
- [`accessibilityAttributedHint`](nsobject-swift.class/accessibilityattributedhint.md)
- [`accessibilityAttributedHintBlock`](nsobject-swift.class/accessibilityattributedhintblock.md)
- [`accessibilityAttributedLabel`](nsobject-swift.class/accessibilityattributedlabel.md)
- [`accessibilityAttributedLabelBlock`](nsobject-swift.class/accessibilityattributedlabelblock.md)
- [`accessibilityAttributedUserInputLabels`](nsobject-swift.class/accessibilityattributeduserinputlabels.md)
- [`accessibilityAttributedUserInputLabelsBlock`](nsobject-swift.class/accessibilityattributeduserinputlabelsblock.md)
- [`accessibilityAttributedValue`](nsobject-swift.class/accessibilityattributedvalue.md)
- [`accessibilityAttributedValueBlock`](nsobject-swift.class/accessibilityattributedvalueblock.md)
- [`accessibilityContainerType`](nsobject-swift.class/accessibilitycontainertype.md)
- [`accessibilityContainerTypeBlock`](nsobject-swift.class/accessibilitycontainertypeblock.md)
- [`accessibilityCustomActionsBlock`](nsobject-swift.class/accessibilitycustomactionsblock.md)
- [`accessibilityCustomRotors`](nsobject-swift.class/accessibilitycustomrotors.md)
- [`accessibilityCustomRotorsBlock`](nsobject-swift.class/accessibilitycustomrotorsblock.md)
- [`accessibilityDecrementBlock`](nsobject-swift.class/accessibilitydecrementblock.md)
- [`accessibilityDirectTouchOptions`](nsobject-swift.class/accessibilitydirecttouchoptions.md)
- [`accessibilityElementsBlock`](nsobject-swift.class/accessibilityelementsblock.md)
- [`accessibilityElementsHidden`](nsobject-swift.class/accessibilityelementshidden.md)
- [`accessibilityElementsHiddenBlock`](nsobject-swift.class/accessibilityelementshiddenblock.md)
- [`accessibilityExpandedStatus`](nsobject-swift.class/accessibilityexpandedstatus.md)
- [`accessibilityExpandedStatusBlock`](nsobject-swift.class/accessibilityexpandedstatusblock.md)
- [`accessibilityFocusedUIElement`](nsobject-swift.class/accessibilityfocuseduielement.md)
- [`accessibilityFrame`](nsobject-swift.class/accessibilityframe.md)
- [`accessibilityFrameBlock`](nsobject-swift.class/accessibilityframeblock.md)
- [`accessibilityHeaderElements`](nsobject-swift.class/accessibilityheaderelements.md)
- [`accessibilityHeaderElementsBlock`](nsobject-swift.class/accessibilityheaderelementsblock.md)
- [`accessibilityHint`](nsobject-swift.class/accessibilityhint.md)
- [`accessibilityHintBlock`](nsobject-swift.class/accessibilityhintblock.md)
- [`accessibilityIdentifierBlock`](nsobject-swift.class/accessibilityidentifierblock.md)
- [`accessibilityIncrementBlock`](nsobject-swift.class/accessibilityincrementblock.md)
- [`accessibilityLabel`](nsobject-swift.class/accessibilitylabel.md)
- [`accessibilityLabelBlock`](nsobject-swift.class/accessibilitylabelblock.md)
- [`accessibilityLanguage`](nsobject-swift.class/accessibilitylanguage.md)
- [`accessibilityLanguageBlock`](nsobject-swift.class/accessibilitylanguageblock.md)
- [`accessibilityMagicTapBlock`](nsobject-swift.class/accessibilitymagictapblock.md)
- [`accessibilityNavigationStyle`](nsobject-swift.class/accessibilitynavigationstyle.md)
- [`accessibilityNavigationStyleBlock`](nsobject-swift.class/accessibilitynavigationstyleblock.md)
- [`accessibilityNextTextNavigationElement`](nsobject-swift.class/accessibilitynexttextnavigationelement.md) — An accessibility element that contains text that semantically follows this element’s text.
- [`accessibilityNextTextNavigationElementBlock`](nsobject-swift.class/accessibilitynexttextnavigationelementblock.md)
- [`accessibilityNotifiesWhenDestroyed`](nsobject-swift.class/accessibilitynotifieswhendestroyed.md) — A Boolean value that indicates whether a custom accessibility object sends a notification when its corresponding UI element is destroyed.
- [`accessibilityPath`](nsobject-swift.class/accessibilitypath.md)
- [`accessibilityPathBlock`](nsobject-swift.class/accessibilitypathblock.md)
- [`accessibilityPerformEscapeBlock`](nsobject-swift.class/accessibilityperformescapeblock.md)
- [`accessibilityPreviousTextNavigationElement`](nsobject-swift.class/accessibilityprevioustextnavigationelement.md) — An accessibility element that contains text that is semantically previous to this element’s text.
- [`accessibilityPreviousTextNavigationElementBlock`](nsobject-swift.class/accessibilityprevioustextnavigationelementblock.md)
- [`accessibilityRespondsToUserInteraction`](nsobject-swift.class/accessibilityrespondstouserinteraction.md)
- [`accessibilityRespondsToUserInteractionBlock`](nsobject-swift.class/accessibilityrespondstouserinteractionblock.md)
- [`accessibilityShouldGroupAccessibilityChildrenBlock`](nsobject-swift.class/accessibilityshouldgroupaccessibilitychildrenblock.md)
- [`accessibilityTextInputResponder`](nsobject-swift.class/accessibilitytextinputresponder.md) — The object that handles text input calls for this accessibility element.
- [`accessibilityTextInputResponderBlock`](nsobject-swift.class/accessibilitytextinputresponderblock.md) — The block to use to handle text input calls to a backing view.
- [`accessibilityTextualContext`](nsobject-swift.class/accessibilitytextualcontext.md)
- [`accessibilityTextualContextBlock`](nsobject-swift.class/accessibilitytextualcontextblock.md)
- [`accessibilityTraits`](nsobject-swift.class/accessibilitytraits.md)
- [`accessibilityTraitsBlock`](nsobject-swift.class/accessibilitytraitsblock.md)
- [`accessibilityUserInputLabels`](nsobject-swift.class/accessibilityuserinputlabels.md)
- [`accessibilityUserInputLabelsBlock`](nsobject-swift.class/accessibilityuserinputlabelsblock.md)
- [`accessibilityValue`](nsobject-swift.class/accessibilityvalue.md)
- [`accessibilityValueBlock`](nsobject-swift.class/accessibilityvalueblock.md)
- [`accessibilityViewIsModal`](nsobject-swift.class/accessibilityviewismodal.md)
- [`accessibilityViewIsModalBlock`](nsobject-swift.class/accessibilityviewismodalblock.md)
- [`automationElements`](nsobject-swift.class/automationelements.md)
- [`automationElementsBlock`](nsobject-swift.class/automationelementsblock.md)
- [`browserAccessibilityDetailsElements`](nsobject-swift.class/browseraccessibilitydetailselements.md)
- [`browserAccessibilityImageDataSize`](nsobject-swift.class/browseraccessibilityimagedatasize-swift.property.md) — Returns the native pixel dimensions of the image represented by this element, or `CGSize.zero` if this element does not represent an image.
- [`browserAccessibilityKeyboardShortcuts`](nsobject-swift.class/browseraccessibilitykeyboardshortcuts.md)
- [`browserAccessibilityOrientation`](nsobject-swift.class/browseraccessibilityorientation.md)
- [`isAccessibilityElement`](nsobject-swift.class/isaccessibilityelement.md)
- [`isAccessibilityElementBlock`](nsobject-swift.class/isaccessibilityelementblock.md)
- [`isSelectable`](nsobject-swift.class/isselectable.md)
- [`objectSpecifier`](nsobject-swift.class/objectspecifier.md) — Returns an object specifier for the receiver.
- [`shouldGroupAccessibilityChildren`](nsobject-swift.class/shouldgroupaccessibilitychildren.md)

### Instance Methods

- [`acceptsPreviewPanelControl(_:)`](nsobject-swift.class/acceptspreviewpanelcontrol(__)~c24bc8.md)
- [`accessibilityElement(at:)`](nsobject-swift.class/accessibilityelement(at_)~65df0a.md)
- [`accessibilityElementCount()`](nsobject-swift.class/accessibilityelementcount().md)
- [`accessibilityHitTest(_:)`](nsobject-swift.class/accessibilityhittest(__)~979fb1.md)
- [`accessibilityHitTest(_:event:)`](nsobject-swift.class/accessibilityhittest(__event_)~7094b9.md)
- [`accessibilityLineEndPositionFromCurrentSelection()`](nsobject-swift.class/accessibilitylineendpositionfromcurrentselection().md)
- [`accessibilityLineRange(forPosition:)`](nsobject-swift.class/accessibilitylinerange(forposition_)~f86b28.md)
- [`accessibilityLineStartPositionFromCurrentSelection()`](nsobject-swift.class/accessibilitylinestartpositionfromcurrentselection().md)
- [`accessibilityZoomIn(at:)`](nsobject-swift.class/accessibilityzoomin(at_)~db4698.md) — Zooms in on the content at the specified point.
- [`accessibilityZoomOut(at:)`](nsobject-swift.class/accessibilityzoomout(at_)~b0ad1e.md) — Zooms out from the content at the specified point.
- [`actionProperty()`](nsobject-swift.class/actionproperty().md) — Sent to the delegate to request the property the action applies to.
- [`attemptRecovery(fromError:optionIndex:)`](nsobject-swift.class/attemptrecovery(fromerror_optionindex_)~2c1897.md) — Implemented to attempt a recovery from an error noted in an application-modal dialog.
- [`attemptRecovery(fromError:optionIndex:delegate:didRecoverSelector:contextInfo:)`](nsobject-swift.class/attemptrecovery(fromerror_optionindex_delegate_didrecoverselector_contextinfo_)~be7351.md) — Implemented to attempt a recovery from an error noted in a document-modal sheet.
- [`authorizationViewCreatedAuthorization(_:)`](nsobject-swift.class/authorizationviewcreatedauthorization(__)~eefae0.md) — Sent to the delegate to indicate the authorization object has been created or changed.
- [`authorizationViewDidAuthorize(_:)`](nsobject-swift.class/authorizationviewdidauthorize(__)~b4f5be.md) — Sent to the delegate to indicate the user was authorized and the authorization view was changed to unlocked.
- [`authorizationViewDidDeauthorize(_:)`](nsobject-swift.class/authorizationviewdiddeauthorize(__)~dd6df8.md) — Sent to the delegate to indicate the user was deauthorized and the authorization view was changed to locked.
- [`authorizationViewDidHide(_:)`](nsobject-swift.class/authorizationviewdidhide(__)~023dce.md) — Sent to the delegate to indicate that the view’s visibility has changed.
- [`authorizationViewReleasedAuthorization(_:)`](nsobject-swift.class/authorizationviewreleasedauthorization(__)~ca6acd.md) — Sent to the delegate to indicate that deauthorization is about to occur.
- [`authorizationViewShouldDeauthorize(_:)`](nsobject-swift.class/authorizationviewshoulddeauthorize(__)~df9de8.md) — Sent to the delegate when a user clicks the open lock icon.
- [`awakeFromNib()`](nsobject-swift.class/awakefromnib().md) — Prepares the receiver for service after it has been loaded from an Interface Builder archive, or nib file.
- [`beginPreviewPanelControl(_:)`](nsobject-swift.class/beginpreviewpanelcontrol(__)~0f2cbd.md)
- [`browserAccessibilityImageData(_:)`](nsobject-swift.class/browseraccessibilityimagedata(__)~872cdb.md)
- [`burnProgressPanel(_:burnDidFinish:)`](nsobject-swift.class/burnprogresspanel(__burndidfinish_)~6537ad.md) — Allows the delegate to handle the end-of-burn feedback.
- [`burnProgressPanelDidFinish(_:)`](nsobject-swift.class/burnprogresspaneldidfinish(__)~7078a8.md) — Notification sent by the panel after ordering out.
- [`burnProgressPanelWillBegin(_:)`](nsobject-swift.class/burnprogresspanelwillbegin(__)~0c5008.md) — Notification sent by the panel before display.
- [`candidates(_:)`](nsobject-swift.class/candidates(__)~147a6b.md) — Returns an array of candidates.
- [`certificatePanelShowHelp(_:)`](nsobject-swift.class/certificatepanelshowhelp(__)~024ac9.md) — Implements custom help behavior for the modal panel.
- [`chooseIdentityPanelShowHelp(_:)`](nsobject-swift.class/chooseidentitypanelshowhelp(__)~b2ee86.md) — Implements custom help behavior for the modal panel.
- [`commitComposition(_:)`](nsobject-swift.class/commitcomposition(__)~d417d1.md) — Informs the controller that the composition should be committed.
- [`composedString(_:)`](nsobject-swift.class/composedstring(__)~6c88fa.md) — Return the current composed string.
- [`compositionParameterView(_:didChangeParameterWithKey:)`](nsobject-swift.class/compositionparameterview(__didchangeparameterwithkey_)~127d60.md) — Called after an input parameter in the composition parameter view has been edited. *(deprecated)*
- [`compositionParameterView(_:shouldDisplayParameterWithKey:attributes:)`](nsobject-swift.class/compositionparameterview(__shoulddisplayparameterwithkey_attributes_)~4a09ea.md) — Allows you to define which composition parameters are visible in the user interface when the composition parameter view refreshes. *(deprecated)*
- [`compositionPickerView(_:didSelect:)`](nsobject-swift.class/compositionpickerview(__didselect_)~dcbd63.md) — Performs custom tasks when the selected composition in the composition picker view changes. *(deprecated)*
- [`compositionPickerViewDidStartAnimating(_:)`](nsobject-swift.class/compositionpickerviewdidstartanimating(__)~824512.md) — Performs custom tasks when the composition picker view starts animating a composition. *(deprecated)*
- [`compositionPickerViewWillStopAnimating(_:)`](nsobject-swift.class/compositionpickerviewwillstopanimating(__)~3c9e60.md) — Performs custom tasks when the composition picker view stops animating a composition. *(deprecated)*
- [`didCommand(by:client:)`](nsobject-swift.class/didcommand(by_client_)~dc4472.md) — Processes a command  generated by user action such as typing certain keys or pressing the mouse button.
- [`doesContain(_:)`](nsobject-swift.class/doescontain(__)~b46b25.md) — Returns a Boolean value that indicates whether the receiver contains a given object.
- [`endPreviewPanelControl(_:)`](nsobject-swift.class/endpreviewpanelcontrol(__)~f3a3ad.md)
- [`eraseProgressPanel(_:eraseDidFinish:)`](nsobject-swift.class/eraseprogresspanel(__erasedidfinish_)~c627f2.md) — Notification sent by the panel before display.
- [`eraseProgressPanelDidFinish(_:)`](nsobject-swift.class/eraseprogresspaneldidfinish(__)~03706c.md) — Notification sent by the panel after ordering out.
- [`eraseProgressPanelWillBegin(_:)`](nsobject-swift.class/eraseprogresspanelwillbegin(__)~a869f3.md) — Notification sent by the panel before display.
- [`exceptionHandler(_:shouldHandle:mask:)`](nsobject-swift.class/exceptionhandler(__shouldhandle_mask_)~2bc3ae.md) — Implemented by the delegate to evaluate whether the delegating exception handler should handle a given exception.
- [`exceptionHandler(_:shouldLogException:mask:)`](nsobject-swift.class/exceptionhandler(__shouldlogexception_mask_)~630db5.md) — Implemented by the delegate to evaluate whether the delegating exception hangler should log a given exception.
- [`fileTransferServicesAbortComplete(_:error:)`](nsobject-swift.class/filetransferservicesabortcomplete(__error_)~e74117.md)
- [`fileTransferServicesConnectionComplete(_:error:)`](nsobject-swift.class/filetransferservicesconnectioncomplete(__error_)~504e4f.md)
- [`fileTransferServicesCopyRemoteFileComplete(_:error:)`](nsobject-swift.class/filetransferservicescopyremotefilecomplete(__error_)~c31ad4.md)
- [`fileTransferServicesCopyRemoteFileProgress(_:transferProgress:)`](nsobject-swift.class/filetransferservicescopyremotefileprogress(__transferprogress_)~5d7800.md)
- [`fileTransferServicesCreateFolderComplete(_:error:folder:)`](nsobject-swift.class/filetransferservicescreatefoldercomplete(__error_folder_)~8ded72.md)
- [`fileTransferServicesDisconnectionComplete(_:error:)`](nsobject-swift.class/filetransferservicesdisconnectioncomplete(__error_)~6d1a8f.md)
- [`fileTransferServicesFilePreparationComplete(_:error:)`](nsobject-swift.class/filetransferservicesfilepreparationcomplete(__error_)~db59fb.md)
- [`fileTransferServicesPathChangeComplete(_:error:finalPath:)`](nsobject-swift.class/filetransferservicespathchangecomplete(__error_finalpath_)~9414c1.md)
- [`fileTransferServicesRemoveItemComplete(_:error:removedItem:)`](nsobject-swift.class/filetransferservicesremoveitemcomplete(__error_removeditem_)~1c024b.md)
- [`fileTransferServicesRetrieveFolderListingComplete(_:error:listing:)`](nsobject-swift.class/filetransferservicesretrievefolderlistingcomplete(__error_listing_)~65b956.md)
- [`fileTransferServicesSendFileComplete(_:error:)`](nsobject-swift.class/filetransferservicessendfilecomplete(__error_)~1e9245.md)
- [`fileTransferServicesSendFileProgress(_:transferProgress:)`](nsobject-swift.class/filetransferservicessendfileprogress(__transferprogress_)~b33e38.md)
- [`handle(_:client:)`](nsobject-swift.class/handle(__client_)~2b5fe0.md) — Handles key down and mouse events.
- [`imageBrowser(_:backgroundWasRightClickedWith:)`](nsobject-swift.class/imagebrowser(__backgroundwasrightclickedwith_)~46cf48.md) — Performs custom tasks when the user right-clicks the image browser view background.
- [`imageBrowser(_:cellWasDoubleClickedAt:)`](nsobject-swift.class/imagebrowser(__cellwasdoubleclickedat_)~fec398.md) — Performs custom tasks when the user double-clicks an item in the image browser view.
- [`imageBrowser(_:cellWasRightClickedAt:with:)`](nsobject-swift.class/imagebrowser(__cellwasrightclickedat_with_)~be4284.md) — Performs custom tasks when the user right-clicks an item in the image browser view.
- [`imageBrowser(_:groupAt:)`](nsobject-swift.class/imagebrowser(__groupat_)~c4e833.md) — Returns the group at the specified index.
- [`imageBrowser(_:itemAt:)`](nsobject-swift.class/imagebrowser(__itemat_)~be7d43.md) — Returns an object for the item in an image browser view that corresponds to the specified index.
- [`imageBrowser(_:moveItemsAt:to:)`](nsobject-swift.class/imagebrowser(__moveitemsat_to_)~decce9.md) — Signals that the specified items should be moved to the specified destination.
- [`imageBrowser(_:removeItemsAt:)`](nsobject-swift.class/imagebrowser(__removeitemsat_)~1ecc95.md) — Signals that a remove operation should be applied to the specified items.
- [`imageBrowser(_:writeItemsAt:to:)`](nsobject-swift.class/imagebrowser(__writeitemsat_to_)~cb176a.md) — Signals that a drag should begin.
- [`imageBrowserSelectionDidChange(_:)`](nsobject-swift.class/imagebrowserselectiondidchange(__)~9184a0.md) — Performs custom tasks when the selection changes.
- [`imageRepresentation()`](nsobject-swift.class/imagerepresentation().md) — Returns the image to display.
- [`imageRepresentationType()`](nsobject-swift.class/imagerepresentationtype().md) — Returns the representation type of the image to display.
- [`imageSubtitle()`](nsobject-swift.class/imagesubtitle().md) — Returns the display subtitle of the image.
- [`imageTitle()`](nsobject-swift.class/imagetitle().md) — Returns the display title of the image.
- [`imageUID()`](nsobject-swift.class/imageuid().md) — Returns a unique string that identifies the data source item.
- [`imageVersion()`](nsobject-swift.class/imageversion().md) — Returns the version of the item.
- [`index(ofAccessibilityElement:)`](nsobject-swift.class/index(ofaccessibilityelement_)~f69852.md)
- [`indicesOfObjects(byEvaluatingObjectSpecifier:)`](nsobject-swift.class/indicesofobjects(byevaluatingobjectspecifier_)~d12c82.md) — Returns the indices of the specified container objects.
- [`inputText(_:client:)`](nsobject-swift.class/inputtext(__client_)~c8f702.md) — Handles key down events that do not map to an action method.
- [`inputText(_:key:modifiers:client:)`](nsobject-swift.class/inputtext(__key_modifiers_client_)~1c8e1b.md) — Receives Unicode, the key code that generated it, and any modifier flags.
- [`isCaseInsensitiveLike(_:)`](nsobject-swift.class/iscaseinsensitivelike(__)~b4bd35.md) — Returns a Boolean value that indicates whether receiver is considered to be “like” a given string when the case of characters in the receiver is ignored.
- [`isEqual(to:)`](nsobject-swift.class/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether the receiver is equal to another given object.
- [`isGreaterThan(_:)`](nsobject-swift.class/isgreaterthan(__)~abc1cc.md) — Returns a Boolean value that indicates whether the receiver is greater than another given object.
- [`isGreaterThanOrEqual(to:)`](nsobject-swift.class/isgreaterthanorequal(to_)~668818.md) — Returns a Boolean value that indicates whether the receiver is greater than or equal to another given object.
- [`isLessThan(_:)`](nsobject-swift.class/islessthan(__)~fd2e53.md) — Returns a Boolean value that indicates whether the receiver is less than another given object.
- [`isLessThanOrEqual(to:)`](nsobject-swift.class/islessthanorequal(to_)~4601b6.md) — Returns a Boolean value that indicates whether the receiver is less than or equal to another given object.
- [`isLike(_:)`](nsobject-swift.class/islike(__)~441c94.md) — Returns a Boolean value that indicates whether the receiver is “like” another given object.
- [`isNotEqual(to:)`](nsobject-swift.class/isnotequal(to_)~ba61be.md) — Returns a Boolean value that indicates whether the receiver is not equal to another given object.
- [`numberOfGroups(inImageBrowser:)`](nsobject-swift.class/numberofgroups(inimagebrowser_)~be6445.md) — Returns the number of groups in an image browser view.
- [`numberOfItems(inImageBrowser:)`](nsobject-swift.class/numberofitems(inimagebrowser_)~8c0e1e.md) — Returns the number of records managed by the data source object.
- [`originalString(_:)`](nsobject-swift.class/originalstring(__)~c5d997.md) — Return the string that consists of the precomposed Unicode characters.
- [`performAction(for:identifier:)`](nsobject-swift.class/performaction(for_identifier_)~74f00f.md) — Sent to the delegate to perform the action.
- [`prepareForInterfaceBuilder()`](nsobject-swift.class/prepareforinterfacebuilder().md) — Called when a designable object is created in Interface Builder.
- [`provideImage(to:commandBuffer:originx:originy:width:height:userInfo:)`](nsobject-swift.class/provideimage(to_commandbuffer_originx_originy_width_height_userinfo_)~f43218.md) — An optional method that an image provider object may implement. With this method, the provider object can use the Metal API to provide pixel data into a MTLTexture when the image object is rendered.
- [`provideImageData(_:bytesPerRow:origin:_:size:_:userInfo:)`](nsobject-swift.class/provideimagedata(__bytesperrow_origin___size___userinfo_)~b09cbf.md) — Supplies data to a `CIImage` object.
- [`quartzFilterManager(_:didAdd:)`](nsobject-swift.class/quartzfiltermanager(__didadd_)~b47085.md)
- [`quartzFilterManager(_:didModifyFilter:)`](nsobject-swift.class/quartzfiltermanager(__didmodifyfilter_)~85841c.md)
- [`quartzFilterManager(_:didRemove:)`](nsobject-swift.class/quartzfiltermanager(__didremove_)~3e4e5b.md)
- [`quartzFilterManager(_:didSelect:)`](nsobject-swift.class/quartzfiltermanager(__didselect_)~b0a1d7.md)
- [`readLinkQuality(forDeviceComplete:device:info:error:)`](nsobject-swift.class/readlinkquality(fordevicecomplete_device_info_error_)~0d273d.md)
- [`readRSSI(forDeviceComplete:device:info:error:)`](nsobject-swift.class/readrssi(fordevicecomplete_device_info_error_)~3ec9f6.md)
- [`saveOptions(_:shouldShowUTType:)`](nsobject-swift.class/saveoptions(__shouldshowuttype_)~a90bea.md) — Called to determine if the specified uniform type identifier should be shown in the save panel.
- [`setSharedObservers(_:)`](nsobject-swift.class/setsharedobservers(__)~322fd5.md)
- [`setupPanel(_:determineBestDeviceOfA:orB:)`](nsobject-swift.class/setuppanel(__determinebestdeviceofa_orb_)~55655d.md) — Allows the delegate to specify which device is its preferred.
- [`setupPanel(_:deviceContainsSuitableMedia:promptString:)`](nsobject-swift.class/setuppanel(__devicecontainssuitablemedia_promptstring_)~89678e.md) — This delegate method allows the delegate to determine if the media inserted in the device is suitable for whatever operation is to be performed.
- [`setupPanel(_:deviceCouldBeTarget:)`](nsobject-swift.class/setuppanel(__devicecouldbetarget_)~ad7c9b.md) — Allows the delegate to determine if device can be used as a target.
- [`setupPanelDeviceSelectionChanged(_:)`](nsobject-swift.class/setuppaneldeviceselectionchanged(__)~583ae0.md) — Sent by the default notification center when the device selection in the panel has changed.
- [`setupPanelShouldHandleMediaReservations(_:)`](nsobject-swift.class/setuppanelshouldhandlemediareservations(__)~419d03.md) — This delegate method allows the delegate to control how media reservations are handled.
- [`shouldEnableAction(for:identifier:)`](nsobject-swift.class/shouldenableaction(for_identifier_)~70f6c3.md) — Sent to the delegate to determine whether the action should be enabled.
- [`title(for:identifier:)`](nsobject-swift.class/title(for_identifier_)~36b8a8.md) — Sent to the delegate to request the title of the menu item for the action.
- [`workflowController(_:didError:)`](nsobject-swift.class/workflowcontroller(__diderror_)~7237e4.md) *(deprecated)*
- [`workflowController(_:didRun:)`](nsobject-swift.class/workflowcontroller(__didrun_)~24bb8b.md) *(deprecated)*
- [`workflowController(_:willRun:)`](nsobject-swift.class/workflowcontroller(__willrun_)~f655ed.md) *(deprecated)*
- [`workflowControllerDidRun(_:)`](nsobject-swift.class/workflowcontrollerdidrun(__)~7ad735.md) *(deprecated)*
- [`workflowControllerDidStop(_:)`](nsobject-swift.class/workflowcontrollerdidstop(__)~6fb3fc.md) *(deprecated)*
- [`workflowControllerWillRun(_:)`](nsobject-swift.class/workflowcontrollerwillrun(__)~cdb529.md) *(deprecated)*
- [`workflowControllerWillStop(_:)`](nsobject-swift.class/workflowcontrollerwillstop(__)~67e5f4.md) *(deprecated)*

### Type Methods

- [`debugDescription()`](nsobject-swift.class/debugdescription().md)
- [`hash()`](nsobject-swift.class/hash().md)

### Default Implementations

- [Equatable Implementations](nsobject-swift.class/equatable-implementations.md)
- [Hashable Implementations](nsobject-swift.class/hashable-implementations.md)

## Relationships

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Classes

- [`Protocol`](protocol.md)
