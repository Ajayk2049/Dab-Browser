package com.dab.browser

import android.content.Context
import android.view.MotionEvent
import org.mozilla.geckoview.GeckoView
import org.mozilla.geckoview.PanZoomController

/**
 * [GeckoView] that records how APZ handled the current gesture's ACTION_DOWN
 * so pull-to-refresh only activates when the touched scroll container is at
 * its top.
 */
class RefreshAwareGeckoView(context: Context) : GeckoView(context) {

    @Volatile
    private var touchResult: PanZoomController.InputResultDetail? = null

    @Volatile
    private var gestureId: Int = 0

    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                val currentGesture = ++gestureId
                touchResult = null
                parent?.requestDisallowInterceptTouchEvent(true)
                onTouchEventForDetailResult(event).accept { detail ->
                    if (currentGesture != gestureId) return@accept
                    touchResult = detail
                    if (canOverscrollTop()) {
                        parent?.requestDisallowInterceptTouchEvent(false)
                    }
                }
                return true
            }
            MotionEvent.ACTION_UP,
            MotionEvent.ACTION_CANCEL -> {
                gestureId++
                touchResult = null
                parent?.requestDisallowInterceptTouchEvent(false)
            }
        }
        return super.onTouchEvent(event)
    }

    fun canOverscrollTop(): Boolean {
        val detail = touchResult ?: return true
        return detail.handledResult() != PanZoomController.INPUT_RESULT_HANDLED_CONTENT &&
            (detail.scrollableDirections() and PanZoomController.SCROLLABLE_FLAG_TOP) == 0 &&
            (detail.overscrollDirections() and PanZoomController.OVERSCROLL_FLAG_VERTICAL) != 0
    }

    fun isContentHandlingTouch(): Boolean =
        touchResult?.handledResult() == PanZoomController.INPUT_RESULT_HANDLED_CONTENT

    fun canScrollVerticallyInGesture(): Boolean {
        val detail = touchResult ?: return false
        val verticalFlags = PanZoomController.SCROLLABLE_FLAG_TOP or PanZoomController.SCROLLABLE_FLAG_BOTTOM
        return (detail.scrollableDirections() and verticalFlags) != 0
    }
}
