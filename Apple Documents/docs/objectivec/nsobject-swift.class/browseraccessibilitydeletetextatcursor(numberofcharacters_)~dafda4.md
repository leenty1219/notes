---
title: "browserAccessibilityDeleteTextAtCursor(numberOfCharacters:)"
path: /documentation/objectivec/nsobject-swift.class/browseraccessibilitydeletetextatcursor(numberofcharacters:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/browseraccessibilitydeletetextatcursor(numberofcharacters:)
kind: method
module: Objective-C Runtime
platforms: "iOS 18.0+, iPadOS 18.0+, macOS, tvOS 18.0+, visionOS 2.0+"
---

# browserAccessibilityDeleteTextAtCursor(numberOfCharacters:)

*Instance Method*

Deletes text from the element at the current cursor position.

**Availability:** iOS 18.0+, iPadOS 18.0+, macOS, tvOS 18.0+, visionOS 2.0+

```swift
func browserAccessibilityDeleteTextAtCursor(numberOfCharacters: Int)
```

## Parameters

- `numberOfCharacters`: The number of characters to delete.

## See Also

### Improving browser accessibility

- [`browserAccessibilityAttributedValue(in:)`](browseraccessibilityattributedvalue(in_)~64ac33.md) — Returns the value for this element within the given range, as an attributed string.
- [`browserAccessibilityInsertTextAtCursor(text:)`](browseraccessibilityinserttextatcursor(text_)~83bc86.md) — Inserts text into the element at the current cursor position.
- [`browserAccessibilitySelectedTextRange()`](browseraccessibilityselectedtextrange().md) — Returns the range of selected text in the element.
- [`browserAccessibilitySetSelectedTextRange(_:)`](browseraccessibilitysetselectedtextrange(__)~92f637.md) — Updates the element’s selected text.
- [`browserAccessibilityValue(in:)`](browseraccessibilityvalue(in_)~a034ef.md) — Returns this element’s value in the given range.
- [`browserAccessibilityContainerType`](browseraccessibilitycontainertype.md) — The kind of container that contains this element.
- [`browserAccessibilityCurrentStatus`](browseraccessibilitycurrentstatus.md) — A string that’s the element’s value for aria-current.
- [`browserAccessibilityHasDOMFocus`](browseraccessibilityhasdomfocus.md) — A Boolean value that indicates whether the element has native focus in the browser Document Object Model.
- [`browserAccessibilityIsRequired`](browseraccessibilityisrequired.md) — A Boolean value that’s the element’s value for aria-required.
- [`browserAccessibilityPressedState`](browseraccessibilitypressedstate.md) — The element’s value for aria-pressed.
- [`browserAccessibilityRoleDescription`](browseraccessibilityroledescription.md) — A string that describes the element’s role for assistive technologies.
- [`browserAccessibilitySortDirection`](browseraccessibilitysortdirection.md) — A string that’s the element’s value for aria-sort.
