package com.dab.browser

import android.app.Dialog
import android.content.Context
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.GradientDrawable
import android.util.TypedValue
import android.view.Gravity
import android.view.ViewGroup
import android.view.Window
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/**
 * Monochrome rounded prompt dialog matching Dab Browser's Flutter UI,
 * replacing the legacy Holo/Theme.Black AlertDialog on extension install/update.
 */
object ExtensionPromptDialog {
    fun show(
        context: Context,
        title: String,
        subtitle: String,
        permissions: List<String>,
        positiveLabel: String,
        negativeLabel: String? = null,
        onPositive: () -> Unit,
        onNegative: () -> Unit = {},
    ) {
        val isDark = (context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
            Configuration.UI_MODE_NIGHT_YES

        val cardBg = Color.parseColor(if (isDark) "#161B26" else "#FFFFFF")
        val cardBorder = Color.parseColor(if (isDark) "#263042" else "#E2E8F0")
        val titleColor = Color.parseColor(if (isDark) "#FFFFFF" else "#0F172A")
        val mutedColor = Color.parseColor(if (isDark) "#94A3B8" else "#64748B")
        val permBg = Color.parseColor(if (isDark) "#0F131C" else "#F8FAFC")
        val permTextColor = Color.parseColor(if (isDark) "#CBD5E1" else "#334155")
        val primaryBg = Color.parseColor(if (isDark) "#FFFFFF" else "#0F172A")
        val primaryFg = Color.parseColor(if (isDark) "#0C0E14" else "#FFFFFF")
        val secondaryBorder = Color.parseColor(if (isDark) "#272E3F" else "#CBD5E1")

        fun dp(value: Int): Int = TypedValue.applyDimension(
            TypedValue.COMPLEX_UNIT_DIP,
            value.toFloat(),
            context.resources.displayMetrics,
        ).toInt()

        val dialog = Dialog(context)
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE)
        dialog.setCanceledOnTouchOutside(true)

        var handled = false
        fun finish(action: () -> Unit) {
            if (handled) return
            handled = true
            dialog.dismiss()
            action()
        }

        val card = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(22), dp(22), dp(22), dp(20))
            background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = dp(24).toFloat()
                setColor(cardBg)
                setStroke(dp(1), cardBorder)
            }
        }

        val titleView = TextView(context).apply {
            text = title
            setTextColor(titleColor)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 19f)
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
        }
        card.addView(titleView)

        val subtitleView = TextView(context).apply {
            text = subtitle
            setTextColor(mutedColor)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f)
            setPadding(0, dp(6), 0, dp(14))
        }
        card.addView(subtitleView)

        if (permissions.isNotEmpty()) {
            val permsBox = LinearLayout(context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(dp(14), dp(12), dp(14), dp(12))
                background = GradientDrawable().apply {
                    shape = GradientDrawable.RECTANGLE
                    cornerRadius = dp(14).toFloat()
                    setColor(permBg)
                    setStroke(dp(1), cardBorder)
                }
            }
            permissions.forEachIndexed { index, perm ->
                val row = TextView(context).apply {
                    text = "\u2022  $perm"
                    setTextColor(permTextColor)
                    setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f)
                    if (index > 0) setPadding(0, dp(6), 0, 0)
                }
                permsBox.addView(row)
            }
            val scroll = ScrollView(context).apply {
                isVerticalScrollBarEnabled = false
                addView(permsBox)
            }
            val maxScrollH = dp(180)
            val scrollLp = LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                if (permissions.size > 5) maxScrollH else ViewGroup.LayoutParams.WRAP_CONTENT,
            ).apply {
                bottomMargin = dp(18)
            }
            card.addView(scroll, scrollLp)
        }

        val buttons = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }

        if (negativeLabel != null) {
            val cancelBtn = TextView(context).apply {
                text = negativeLabel
                gravity = Gravity.CENTER
                setTextColor(titleColor)
                setTextSize(TypedValue.COMPLEX_UNIT_SP, 14.5f)
                typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
                background = GradientDrawable().apply {
                    shape = GradientDrawable.RECTANGLE
                    cornerRadius = dp(14).toFloat()
                    setColor(Color.TRANSPARENT)
                    setStroke(dp(1), secondaryBorder)
                }
                setOnClickListener { finish(onNegative) }
            }
            val cancelLp = LinearLayout.LayoutParams(0, dp(44), 1f).apply {
                marginEnd = dp(10)
            }
            buttons.addView(cancelBtn, cancelLp)
        }

        val addBtn = TextView(context).apply {
            text = positiveLabel
            gravity = Gravity.CENTER
            setTextColor(primaryFg)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 14.5f)
            typeface = Typeface.create("sans-serif-medium", Typeface.BOLD)
            background = GradientDrawable().apply {
                shape = GradientDrawable.RECTANGLE
                cornerRadius = dp(14).toFloat()
                setColor(primaryBg)
            }
            setOnClickListener { finish(onPositive) }
        }
        val addLp = LinearLayout.LayoutParams(0, dp(44), 1f)
        buttons.addView(addBtn, addLp)

        card.addView(buttons)

        dialog.setContentView(card)
        dialog.setOnCancelListener {
            if (!handled) {
                handled = true
                onNegative()
            }
        }
        dialog.window?.apply {
            setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
            setDimAmount(0.55f)
            val width = (context.resources.displayMetrics.widthPixels * 0.88f).toInt()
                .coerceAtMost(dp(380))
            setLayout(width, ViewGroup.LayoutParams.WRAP_CONTENT)
        }
        dialog.show()
    }
}
