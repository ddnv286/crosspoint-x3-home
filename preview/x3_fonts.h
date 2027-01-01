// The firmware's own UI fonts (ASCII) for the desktop preview: an app's SMALL, BODY and TITLE
// are Ubuntu 10, 12 and 12. The preview target has no bold, so TITLE, which this app always
// draws bold, is the bold face.
#pragma once
#include <FreeInkUIFont.h>
#include <builtinFonts/ubuntu_10_regular.h>
#include <builtinFonts/ubuntu_12_bold.h>
#include <builtinFonts/ubuntu_12_regular.h>

struct X3Font {
  freeink::ui::FontGlyph glyphs[95];
  freeink::ui::BitmapFont font;
  explicit X3Font(const EpdFontData& d) {
    for (uint32_t cp = 32; cp < 127; ++cp) {
      const EpdGlyph* g = nullptr;
      for (uint32_t i = 0; i < d.intervalCount && !g; ++i)
        if (cp >= d.intervals[i].first && cp <= d.intervals[i].last)
          g = &d.glyph[d.intervals[i].offset + cp - d.intervals[i].first];
      glyphs[cp - 32] = g ? freeink::ui::FontGlyph{static_cast<uint16_t>(g->dataOffset), g->width, g->height,
                                                   static_cast<uint8_t>(fp4::toPixel(g->advanceX)),
                                                   static_cast<int8_t>(g->left), static_cast<int8_t>(-g->top)}
                          : freeink::ui::FontGlyph{};
    }
    font = {d.bitmap, glyphs, 32, 126, d.advanceY, static_cast<uint8_t>(d.ascender), 30, 30, 1};
  }
};
inline X3Font x3Small(ubuntu_10_regular), x3Body(ubuntu_12_regular), x3Title(ubuntu_12_bold);
