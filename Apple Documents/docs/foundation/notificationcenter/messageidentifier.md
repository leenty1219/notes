---
title: "NotificationCenter.MessageIdentifier"
path: /documentation/foundation/notificationcenter/messageidentifier
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier
kind: protocol
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NotificationCenter.MessageIdentifier

*Protocol*

An optional identifier to associate a given message with a given type.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol MessageIdentifier
```

## Overview

Implement a `MessageIdentifier` to provide a typed, ergonomic experience at the call point, as described in [SE-0299](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0299-extend-generic-static-member-lookup.md).

For example, given `ExampleMessage` with a `Subject` called `ExampleSubject`:

```swift
extension NotificationCenter.MessageIdentifier where Self == NotificationCenter.BaseMessageIdentifier<ExampleMessage> {
    static var eventDidOccur: Self { .init() }
}
```

This simplifies the call point for clients, as seen here:

```swift
let token = center.addObserver(of: exampleSubject, for: .eventDidOccur) { ... }
```

## Topics

### Declaring the message type

- [`MessageType`](messageidentifier/messagetype.md)

### Identifying cookie storage messages

- [`cookiesChanged`](messageidentifier/cookieschanged.md) — An identifier for a message about a cookie storage instance’s cookies changing.

### Identifying undo manager messages

- [`willUndoChange`](messageidentifier/willundochange.md) — An identifier for a message about an undo manager preparing to perform an undo.
- [`didUndoChange`](messageidentifier/didundochange.md) — An identifier for a message about an undo manager having performed an undo.
- [`willRedoChange`](messageidentifier/willredochange.md) — An identifier for a message about an undo manager preparing to perform a redo.
- [`didRedoChange`](messageidentifier/didredochange.md) — An identifier for a message about an undo manager having performed a redo.
- [`checkpoint`](messageidentifier/checkpoint.md) — An identifier for a message about an undo manager reaching a checkpoint.
- [`didOpenUndoGroup`](messageidentifier/didopenundogroup.md) — An identifier for a message about an undo manager having opened an undo group.
- [`willCloseUndoGroup`](messageidentifier/willcloseundogroup.md) — An identifier for a message about an undo manager preparing to close an undo group.
- [`didCloseUndoGroup`](messageidentifier/didcloseundogroup.md) — An identifier for a message about an undo manager having closed an undo group.

### Identifying defaults messages

- [`didChange`](messageidentifier/didchange-187tw.md) — An identifier for a message about a change in a user defaults setting.
- [`sizeLimitExceeded`](messageidentifier/sizelimitexceeded.md) — An identifier for a message about a user defaults database exceeding its maximum size.

### Identifying metadata query messages

- [`didStartGathering`](messageidentifier/didstartgathering.md) — An identifier for a message about a metadata query that is starting its initial result gathering.
- [`didFinishGathering`](messageidentifier/didfinishgathering.md) — An identifier for a message about a metadata query that finished its initial result gathering.

### Identifying calendar, date, and time zone messages

- [`calendarDayChanged`](messageidentifier/calendardaychanged.md) — An identifier for a message about a change in calendar day.
- [`systemClockDidChange`](messageidentifier/systemclockdidchange.md) — An identifier for a message about a change in the system clock.
- [`systemTimeZoneDidChange`](messageidentifier/systemtimezonedidchange.md) — An identifier for a message about a change in the system time zone.

### Identifying locale messages

- [`currentLocaleDidChange`](messageidentifier/currentlocaledidchange.md) — An identifier for a message about a change in current locale.

### Identifying bundle messages

- [`didLoad`](messageidentifier/didload.md) — An identifier for a message about a bundle dynamically loading a class.

### Identifying process info messages

- [`powerStateDidChange`](messageidentifier/powerstatedidchange.md) — An identifier for a message about a power state change.
- [`thermalStateDidChange`](messageidentifier/thermalstatedidchange.md) — An identifier for a message about a thermal state change.
- [`didTerminate`](messageidentifier/didterminate.md) — An identifier for a message about a stopped task.

### Identifying file handle messages

- [`connectionAccepted`](messageidentifier/connectionaccepted.md) — An identifier for a message about a file handle accepting a connection.
- [`dataAvailable`](messageidentifier/dataavailable.md) — An identifier for a message about a file handle having data available for reading.
- [`readToEndOfFileCompletion`](messageidentifier/readtoendoffilecompletion.md) — An identifier for a message about a file handle having reached the end of a file or communication channel.
- [`readCompletion`](messageidentifier/readcompletion.md) — An identifier for a message about a file handle having read the currently available data from a file or communication channel.

### Identifying port messages

- [`didBecomeInvalid`](messageidentifier/didbecomeinvalid.md) — An identifier for a message about a port becoming invalid.

### Identifying file manager messages

- [`ubiquityIdentityDidChange`](messageidentifier/ubiquityidentitydidchange.md) — An identifier for a message about a file manager’s ubiquity identity changing.

### Identifying bundle resource request messages

- [`lowDiskSpace`](messageidentifier/lowdiskspace.md) — An identifier for a message about the available disk space getting low. *(deprecated)*

### Identifying extension messages

- [`didBecomeActive`](messageidentifier/didbecomeactive-79dvm.md) — An identifier for a message about a host app moving from the inactive to the active state.
- [`willResignActive`](messageidentifier/willresignactive-9z4xc.md) — An identifier for a message about a host app moving from the active to the inactive state.
- [`didEnterBackground`](messageidentifier/didenterbackground-5gdtk.md) — An identifier for a message about a host app beginning to run in the background.
- [`willEnterForeground`](messageidentifier/willenterforeground-p1og.md) — An identifier for a message about a host app preparing to run in the foreground.

### Identifying UIKit accessibility messages

- [`switchControlStatusDidChange`](messageidentifier/switchcontrolstatusdidchange.md)
- [`elementFocused`](messageidentifier/elementfocused.md)
- [`reduceTransparencyStatusDidChange`](messageidentifier/reducetransparencystatusdidchange.md)
- [`announcementDidFinish`](messageidentifier/announcementdidfinish.md)
- [`boldTextStatusDidChange`](messageidentifier/boldtextstatusdidchange.md)
- [`closedCaptioningStatusDidChange`](messageidentifier/closedcaptioningstatusdidchange.md)
- [`darkerSystemColorsStatusDidChange`](messageidentifier/darkersystemcolorsstatusdidchange.md)
- [`grayscaleStatusDidChange`](messageidentifier/grayscalestatusdidchange.md)
- [`invertColorsStatusDidChange`](messageidentifier/invertcolorsstatusdidchange.md)
- [`assistiveTouchStatusDidChange`](messageidentifier/assistivetouchstatusdidchange.md)
- [`guidedAccessStatusDidChange`](messageidentifier/guidedaccessstatusdidchange.md)
- [`monoAudioStatusDidChange`](messageidentifier/monoaudiostatusdidchange.md)
- [`speakScreenStatusDidChange`](messageidentifier/speakscreenstatusdidchange.md)
- [`speakSelectionStatusDidChange`](messageidentifier/speakselectionstatusdidchange.md)
- [`hearingDevicePairedEarDidChange`](messageidentifier/hearingdevicepairedeardidchange.md)
- [`reduceMotionStatusDidChange`](messageidentifier/reducemotionstatusdidchange.md)
- [`shakeToUndoDidChange`](messageidentifier/shaketoundodidchange.md)
- [`voiceOverStatusDidChange`](messageidentifier/voiceoverstatusdidchange.md)
- [`buttonShapesEnabledStatusDidChange`](messageidentifier/buttonshapesenabledstatusdidchange.md) *(deprecated)*

### Identifying UIKit app life cycle messages

- [`didFinishLaunching`](messageidentifier/didfinishlaunching.md)
- [`didBecomeActive`](messageidentifier/didbecomeactive-2hcfs.md)
- [`didEnterBackground`](messageidentifier/didenterbackground-1u5sm.md)
- [`willEnterForeground`](messageidentifier/willenterforeground-95zi8.md)
- [`willResignActive`](messageidentifier/willresignactive-4rf2p.md)
- [`didReceiveMemoryWarning`](messageidentifier/didreceivememorywarning.md)
- [`significantTimeChange`](messageidentifier/significanttimechange.md)
- [`backgroundRefreshStatusDidChange`](messageidentifier/backgroundrefreshstatusdidchange.md)
- [`userDidTakeScreenshot`](messageidentifier/userdidtakescreenshot.md)

### Identifying UIKit content size messages

- [`contentSizeCategoryDidChange`](messageidentifier/contentsizecategorydidchange.md)

### Identifying UIKIt device messages

- [`batteryLevelDidChange`](messageidentifier/batteryleveldidchange.md)
- [`batteryStateDidChange`](messageidentifier/batterystatedidchange.md)
- [`orientationDidChange`](messageidentifier/orientationdidchange.md)
- [`proximityStateDidChange`](messageidentifier/proximitystatedidchange.md)

### Identifying UIKit document messages

- [`stateChanged`](messageidentifier/statechanged.md)

### Identifying UIKit pasteboard messages

- [`changed`](messageidentifier/changed-28zxj.md)
- [`removed`](messageidentifier/removed.md)

### Identifying UIKit responder messages

- [`keyboardWillChangeFrame`](messageidentifier/keyboardwillchangeframe.md)
- [`keyboardDidChangeFrame`](messageidentifier/keyboarddidchangeframe.md)
- [`keyboardWillHide`](messageidentifier/keyboardwillhide.md)
- [`keyboardDidHide`](messageidentifier/keyboarddidhide.md)
- [`keyboardWillShow`](messageidentifier/keyboardwillshow.md)
- [`keyboardDidShow`](messageidentifier/keyboarddidshow.md)

### Identifying UIKit screen messages

- [`brightnessDidChange`](messageidentifier/brightnessdidchange.md)
- [`modeDidChange`](messageidentifier/modedidchange.md)
- [`capturedDidChange`](messageidentifier/captureddidchange.md)
- [`referenceDisplayModeStatusDidChange`](messageidentifier/referencedisplaymodestatusdidchange.md)

### Identifying UIKit text field messages

- [`textDidBeginEditing`](messageidentifier/textdidbeginediting-7lt1k.md)
- [`textDidChange`](messageidentifier/textdidchange-9363k.md)
- [`textDidEndEditing`](messageidentifier/textdidendediting-4r8fw.md)

### Identifying UIKit text input mode messages

- [`currentInputModeDidChange`](messageidentifier/currentinputmodedidchange.md)

### Identifying UIKit text view messages

- [`textDidBeginEditing`](messageidentifier/textdidbeginediting-9y8tn.md)
- [`textDidChange`](messageidentifier/textdidchange-8ns63.md)
- [`textDidEndEditing`](messageidentifier/textdidendediting-6cmke.md)

### Identifying UIKit view controller messages

- [`didBecomeVisible`](messageidentifier/didbecomevisible.md)
- [`didBecomeHidden`](messageidentifier/didbecomehidden.md)
- [`showDetailTargetDidChange`](messageidentifier/showdetailtargetdidchange.md)

### Identifying UIKit focus messages

- [`movementDidFail`](messageidentifier/movementdidfail.md)

### Identifying UIKit pointer lock state messages

- [`didChange`](messageidentifier/didchange-7wty5.md)

### Identifying UIKit scene messages

- [`systemProtectionDidChange`](messageidentifier/systemprotectiondidchange.md)
- [`willConnect`](messageidentifier/willconnect.md)
- [`willEnterForeground`](messageidentifier/willenterforeground-992xq.md)
- [`didActivate`](messageidentifier/didactivate.md)
- [`willDeactivate`](messageidentifier/willdeactivate.md)
- [`didEnterBackground`](messageidentifier/didenterbackground-5fqw0.md)

### Identifying AppKit workspace messages

- [`didHideApplication`](messageidentifier/didhideapplication.md)
- [`didUnhideApplication`](messageidentifier/didunhideapplication.md)
- [`willLaunchApplication`](messageidentifier/willlaunchapplication.md)
- [`didLaunchApplication`](messageidentifier/didlaunchapplication.md)
- [`willSleep`](messageidentifier/willsleep.md)
- [`didWake`](messageidentifier/didwake.md)
- [`didTerminateApplication`](messageidentifier/didterminateapplication.md)
- [`didMountVolume`](messageidentifier/didmountvolume.md)
- [`willUnmountVolume`](messageidentifier/willunmountvolume.md)
- [`didUnmountVolume`](messageidentifier/didunmountvolume.md)
- [`didActivateApplication`](messageidentifier/didactivateapplication.md)
- [`didDeactivateApplication`](messageidentifier/diddeactivateapplication.md)
- [`didRenameVolume`](messageidentifier/didrenamevolume.md)
- [`sessionDidBecomeActive`](messageidentifier/sessiondidbecomeactive.md)
- [`sessionDidResignActive`](messageidentifier/sessiondidresignactive.md)
- [`didChangeFileLabels`](messageidentifier/didchangefilelabels.md)
- [`screensDidSleep`](messageidentifier/screensdidsleep.md)
- [`screensDidWake`](messageidentifier/screensdidwake.md)
- [`activeSpaceDidChange`](messageidentifier/activespacedidchange.md)
- [`accessibilityDisplayOptionsDidChange`](messageidentifier/accessibilitydisplayoptionsdidchange.md)
- [`shouldBeginSuppressingHighDynamicRangeContent`](messageidentifier/shouldbeginsuppressinghighdynamicrangecontent.md)
- [`shouldEndSuppressingHighDynamicRangeContent`](messageidentifier/shouldendsuppressinghighdynamicrangecontent.md)

### Identifying EventKit messages

- [`changed`](messageidentifier/changed-50yz5.md) — A notification posted when changes are made to the Calendar or Reminders database.

### Identifying iTunes library messages

- [`didChange`](messageidentifier/didchange-1coqh.md)

### Type Properties

- [`accessoryDidConnect`](messageidentifier/accessorydidconnect.md)
- [`accessoryDidDisconnect`](messageidentifier/accessorydiddisconnect.md)
- [`applicationAccessibilityEnabledDidChange`](messageidentifier/applicationaccessibilityenableddidchange.md) — Shorthand identifier for `AccessibilitySettings/ApplicationAccessibilityEnabledDidChangeMessage`.
- [`boundsDidChange`](messageidentifier/boundsdidchange.md)
- [`colorDidChange`](messageidentifier/colordidchange.md)
- [`colorSpaceDidChange`](messageidentifier/colorspacedidchange.md)
- [`columnConfigurationDidChange`](messageidentifier/columnconfigurationdidchange.md)
- [`columnDidMove`](messageidentifier/columndidmove-78e2d.md)
- [`columnDidMove`](messageidentifier/columndidmove-9tkq6.md)
- [`columnDidResize`](messageidentifier/columndidresize-5pxs4.md)
- [`columnDidResize`](messageidentifier/columndidresize-7ktag.md)
- [`contextHelpModeDidActivate`](messageidentifier/contexthelpmodedidactivate.md)
- [`contextHelpModeDidDeactivate`](messageidentifier/contexthelpmodediddeactivate.md)
- [`conversationHistoryDidUpdateMessage`](messageidentifier/conversationhistorydidupdatemessage.md)
- [`didAddItem`](messageidentifier/didadditem.md)
- [`didBecomeActive`](messageidentifier/didbecomeactive-2y311.md)
- [`didBecomeActive`](messageidentifier/didbecomeactive-546kc.md)
- [`didBecomeCurrent`](messageidentifier/didbecomecurrent-9p0n4.md) — The identifier of the message that posts after a game controller becomes the most recently used controller.
- [`didBecomeCurrent`](messageidentifier/didbecomecurrent-9zfc.md) — The identifier of the message that posts after a mouse becomes the most recently used mouse.
- [`didBecomeInactive`](messageidentifier/didbecomeinactive.md)
- [`didBecomeKey`](messageidentifier/didbecomekey-3qijm.md)
- [`didBecomeKey`](messageidentifier/didbecomekey-6kgub.md)
- [`didBecomeMain`](messageidentifier/didbecomemain.md)
- [`didBeginEditing`](messageidentifier/didbeginediting.md)
- [`didBeginTracking`](messageidentifier/didbegintracking.md)
- [`didChange`](messageidentifier/didchange-1ebzb.md)
- [`didChange`](messageidentifier/didchange-96f1i.md)
- [`didChange`](messageidentifier/didchange-ywl6.md)
- [`didChangeAutomaticCapitalization`](messageidentifier/didchangeautomaticcapitalization.md)
- [`didChangeAutomaticDashSubstitution`](messageidentifier/didchangeautomaticdashsubstitution.md)
- [`didChangeAutomaticInlinePrediction`](messageidentifier/didchangeautomaticinlineprediction.md)
- [`didChangeAutomaticPeriodSubstitution`](messageidentifier/didchangeautomaticperiodsubstitution.md)
- [`didChangeAutomaticQuoteSubstitution`](messageidentifier/didchangeautomaticquotesubstitution.md)
- [`didChangeAutomaticSpellingCorrection`](messageidentifier/didchangeautomaticspellingcorrection.md)
- [`didChangeAutomaticTextCompletion`](messageidentifier/didchangeautomatictextcompletion.md)
- [`didChangeAutomaticTextReplacement`](messageidentifier/didchangeautomatictextreplacement.md)
- [`didChangeBackingProperties`](messageidentifier/didchangebackingproperties.md)
- [`didChangeItem`](messageidentifier/didchangeitem.md)
- [`didChangeOcclusionState`](messageidentifier/didchangeocclusionstate-5853a.md)
- [`didChangeOcclusionState`](messageidentifier/didchangeocclusionstate-99vn6.md)
- [`didChangeScreen`](messageidentifier/didchangescreen.md)
- [`didChangeScreenParameters`](messageidentifier/didchangescreenparameters.md)
- [`didChangeScreenProfile`](messageidentifier/didchangescreenprofile.md)
- [`didChangeSelection`](messageidentifier/didchangeselection.md)
- [`didChangeTypingAttributes`](messageidentifier/didchangetypingattributes.md)
- [`didClose`](messageidentifier/didclose.md)
- [`didConnect`](messageidentifier/didconnect-2pidr.md) — The identifier of the message that posts after a mouse accessory connects to the device.
- [`didConnect`](messageidentifier/didconnect-39qlx.md) — The identifier of the message that posts after a racing wheel accessory connects to the device.
- [`didConnect`](messageidentifier/didconnect-3d7x9.md) — The identifier of the message that posts after a game controller accessory connects to the device.
- [`didConnect`](messageidentifier/didconnect-6zuxs.md) — The identifier of the message that posts after a keyboard accessory connects to the device.
- [`didConnect`](messageidentifier/didconnect-oq29.md) — The identifier of the message that posts after a spatial accessory connects to the device.
- [`didConnect`](messageidentifier/didconnect-wf9.md) — The identifier of the message that posts after a stylus accessory connects to the device.
- [`didDeminiaturize`](messageidentifier/diddeminiaturize.md)
- [`didDisconnect`](messageidentifier/diddisconnect-127wj.md) — The identifier of the message that posts after a racing wheel accessory disconnects from the device.
- [`didDisconnect`](messageidentifier/diddisconnect-3p6qi.md) — The identifier of the message that posts after a stylus accessory disconnects from the device.
- [`didDisconnect`](messageidentifier/diddisconnect-5s9vw.md) — The identifier of the message that posts after a mouse accessory disconnects from the device.
- [`didDisconnect`](messageidentifier/diddisconnect-97jtl.md) — The identifier of the message that posts after a keyboard accessory disconnects from the device.
- [`didDisconnect`](messageidentifier/diddisconnect-9qi2f.md) — The identifier of the message that posts after a spatial accessory disconnects from the device.
- [`didDisconnect`](messageidentifier/diddisconnect-9ymbl.md) — The identifier of the message that posts after a game controller accessory disconnects from the device.
- [`didEndEditing`](messageidentifier/didendediting.md)
- [`didEndLiveMagnify`](messageidentifier/didendlivemagnify.md)
- [`didEndLiveResize`](messageidentifier/didendliveresize.md)
- [`didEndLiveScroll`](messageidentifier/didendlivescroll.md)
- [`didEndSheet`](messageidentifier/didendsheet.md)
- [`didEndTracking`](messageidentifier/didendtracking.md)
- [`didEnterFullScreen`](messageidentifier/didenterfullscreen.md)
- [`didEnterVersionBrowser`](messageidentifier/didenterversionbrowser.md)
- [`didExitFullScreen`](messageidentifier/didexitfullscreen.md)
- [`didExitVersionBrowser`](messageidentifier/didexitversionbrowser.md)
- [`didExpose`](messageidentifier/didexpose.md)
- [`didFinishRestoringWindows`](messageidentifier/didfinishrestoringwindows.md)
- [`didHide`](messageidentifier/didhide.md)
- [`didLiveScroll`](messageidentifier/didlivescroll.md)
- [`didMergeChanges`](messageidentifier/didmergechanges.md)
- [`didMergeChangesAsync`](messageidentifier/didmergechangesasync.md)
- [`didMiniaturize`](messageidentifier/didminiaturize.md)
- [`didMove`](messageidentifier/didmove.md)
- [`didMoveToWritableLocation`](messageidentifier/didmovetowritablelocation.md)
- [`didRemoveItem`](messageidentifier/didremoveitem-4hapv.md)
- [`didRemoveItem`](messageidentifier/didremoveitem-bimz.md)
- [`didResignActive`](messageidentifier/didresignactive.md)
- [`didResignKey`](messageidentifier/didresignkey-11hzh.md)
- [`didResignKey`](messageidentifier/didresignkey-2dgp0.md)
- [`didResignMain`](messageidentifier/didresignmain.md)
- [`didResize`](messageidentifier/didresize.md)
- [`didResizeSubviews`](messageidentifier/didresizesubviews.md)
- [`didSave`](messageidentifier/didsave.md)
- [`didSaveObjectIDs`](messageidentifier/didsaveobjectids.md)
- [`didSaveObjectIDsAsync`](messageidentifier/didsaveobjectidsasync.md)
- [`didSendAction`](messageidentifier/didsendaction.md)
- [`didShow`](messageidentifier/didshow.md)
- [`didStopBeingCurrent`](messageidentifier/didstopbeingcurrent-2sc31.md) — The identifier of the message that posts after a mouse stops being longer the most recently used mouse.
- [`didStopBeingCurrent`](messageidentifier/didstopbeingcurrent-9pdq9.md) — The identifier of the message that posts after a game controller stops being longer the most recently used controller.
- [`didUnhide`](messageidentifier/didunhide.md)
- [`didUpdate`](messageidentifier/didupdate-p3fm.md)
- [`didUpdate`](messageidentifier/didupdate-vu3m.md)
- [`didUpdateWindows`](messageidentifier/didupdatewindows.md)
- [`displayGenlockModeChanged`](messageidentifier/displaygenlockmodechanged.md) — Identifies `CMClock/DisplayGenlockModeChangedMessage`.
- [`eventChanged`](messageidentifier/eventchanged.md)
- [`fontSetChanged`](messageidentifier/fontsetchanged.md)
- [`frameDidChange`](messageidentifier/framedidchange.md)
- [`indexDidUpdate`](messageidentifier/indexdidupdate.md)
- [`itemDidCollapse`](messageidentifier/itemdidcollapse.md)
- [`itemDidExpand`](messageidentifier/itemdidexpand.md)
- [`itemWillCollapse`](messageidentifier/itemwillcollapse.md)
- [`itemWillExpand`](messageidentifier/itemwillexpand.md)
- [`keyboardSelectionDidChange`](messageidentifier/keyboardselectiondidchange.md)
- [`objectsDidChange`](messageidentifier/objectsdidchange.md)
- [`preferredScrollerStyleDidChange`](messageidentifier/preferredscrollerstyledidchange.md)
- [`protectedDataDidBecomeAvailable`](messageidentifier/protecteddatadidbecomeavailable-3di2c.md)
- [`protectedDataDidBecomeAvailable`](messageidentifier/protecteddatadidbecomeavailable-6h44m.md)
- [`protectedDataWillBecomeUnavailable`](messageidentifier/protecteddatawillbecomeunavailable-1izcs.md)
- [`protectedDataWillBecomeUnavailable`](messageidentifier/protecteddatawillbecomeunavailable-3n08h.md)
- [`radioAccessTechnologyDidChange`](messageidentifier/radioaccesstechnologydidchange.md)
- [`registrationsChanged`](messageidentifier/registrationschanged.md)
- [`registryDidChange`](messageidentifier/registrydidchange.md)
- [`remoteChange`](messageidentifier/remotechange.md)
- [`resumptionRecommendation`](messageidentifier/resumptionrecommendation.md)
- [`rowsDidChange`](messageidentifier/rowsdidchange.md)
- [`selectedAlternativeString`](messageidentifier/selectedalternativestring.md)
- [`selectionDidChange`](messageidentifier/selectiondidchange-2akj4.md)
- [`selectionDidChange`](messageidentifier/selectiondidchange-676mh.md)
- [`selectionDidChange`](messageidentifier/selectiondidchange-72x2p.md)
- [`selectionDidChange`](messageidentifier/selectiondidchange-7qmnc.md)
- [`selectionIsChanging`](messageidentifier/selectionischanging-2i647.md)
- [`selectionIsChanging`](messageidentifier/selectionischanging-5u4tc.md)
- [`selectionIsChanging`](messageidentifier/selectionischanging-abh0.md)
- [`storesDidChange`](messageidentifier/storesdidchange.md)
- [`storesDidChangeAsync`](messageidentifier/storesdidchangeasync.md)
- [`systemColorsDidChange`](messageidentifier/systemcolorsdidchange.md)
- [`systemPrefersReducedResourceUsageDidChange`](messageidentifier/systemprefersreducedresourceusagedidchange.md)
- [`tagsDidChange`](messageidentifier/tagsdidchange.md)
- [`textDidBeginEditing`](messageidentifier/textdidbeginediting-45vc.md)
- [`textDidChange`](messageidentifier/textdidchange-5j4s4.md)
- [`textDidEndEditing`](messageidentifier/textdidendediting-5yxiy.md)
- [`textMessageAvailabilityDidChange`](messageidentifier/textmessageavailabilitydidchange.md) — Notification posted when text message availability changes.
- [`tokensDidExpire`](messageidentifier/tokensdidexpire.md)
- [`userPreferencesDidChange`](messageidentifier/userpreferencesdidchange.md)
- [`willAddItem`](messageidentifier/willadditem.md)
- [`willBecomeActive`](messageidentifier/willbecomeactive.md)
- [`willBeginSheet`](messageidentifier/willbeginsheet.md)
- [`willChangeNotifyingTextView`](messageidentifier/willchangenotifyingtextview.md)
- [`willClose`](messageidentifier/willclose-2wsvs.md)
- [`willClose`](messageidentifier/willclose-4565q.md)
- [`willDismiss`](messageidentifier/willdismiss.md)
- [`willEnterFullScreen`](messageidentifier/willenterfullscreen.md)
- [`willEnterVersionBrowser`](messageidentifier/willenterversionbrowser.md)
- [`willExitFullScreen`](messageidentifier/willexitfullscreen.md)
- [`willExitVersionBrowser`](messageidentifier/willexitversionbrowser.md)
- [`willFinishLaunching`](messageidentifier/willfinishlaunching.md)
- [`willHide`](messageidentifier/willhide.md)
- [`willMiniaturize`](messageidentifier/willminiaturize.md)
- [`willMove`](messageidentifier/willmove.md)
- [`willPopUp`](messageidentifier/willpopup-4czk2.md)
- [`willPopUp`](messageidentifier/willpopup-81zuu.md)
- [`willPopUp`](messageidentifier/willpopup-8ycpp.md)
- [`willResignActive`](messageidentifier/willresignactive-9aumz.md)
- [`willResizeSubviews`](messageidentifier/willresizesubviews.md)
- [`willSave`](messageidentifier/willsave.md)
- [`willSendAction`](messageidentifier/willsendaction.md)
- [`willShow`](messageidentifier/willshow.md)
- [`willStartLiveMagnify`](messageidentifier/willstartlivemagnify.md)
- [`willStartLiveResize`](messageidentifier/willstartliveresize.md)
- [`willStartLiveScroll`](messageidentifier/willstartlivescroll.md)
- [`willTerminate`](messageidentifier/willterminate-1u238.md)
- [`willTerminate`](messageidentifier/willterminate-7lu3s.md)
- [`willUnhide`](messageidentifier/willunhide.md)
- [`willUpdateWindows`](messageidentifier/willupdatewindows.md)

## Relationships

### Conforming Types

- [`NotificationCenter.BaseMessageIdentifier`](basemessageidentifier.md) — A type for use when defining optional Message identifiers.

## See Also

### Using message identifiers

- [`NotificationCenter.BaseMessageIdentifier`](basemessageidentifier.md) — A type for use when defining optional Message identifiers.
