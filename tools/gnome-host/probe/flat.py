"""Analysis, no measurement: flattens a serialized GSK render node file (written by the probes) into one line per
drawing node with absolute logical coordinates, read through GSK's public node API (Gsk.RenderNode.deserialize and
the node classes' getters).

usage: flat.py FILE.nodes.txt [...]   -> prints FILE: items as JSON lines
       import flat; flat.items(path) -> list of dicts
"""
import sys, json, gi
gi.require_version('Gsk', '4.0'); gi.require_version('Gtk', '4.0')
from gi.repository import Gsk, GLib, Graphene


def col(c):
    return '#%02x%02x%02x%02x' % tuple(int(round(max(0, min(1, x)) * 255)) for x in (c.red, c.green, c.blue, c.alpha))


def colf(c):
    return [round(c.red, 5), round(c.green, 5), round(c.blue, 5), round(c.alpha, 5)]


def rr(r, dx, dy):
    b = r.bounds
    cs = [r.corner[i] for i in range(4)]
    return {'rect': [round(b.get_x() + dx, 3), round(b.get_y() + dy, 3), round(b.get_width(), 3), round(b.get_height(), 3)],
            'radii': [[round(c.width, 3), round(c.height, 3)] for c in cs]}


def rect(b, dx, dy):
    return [round(b.get_x() + dx, 3), round(b.get_y() + dy, 3), round(b.get_width(), 3), round(b.get_height(), 3)]


def walk(n, dx, dy, op, out, path, sx=1.0, sy=1.0):
    t = n.get_node_type()
    name = t.value_nick if hasattr(t, 'value_nick') else str(t)
    if isinstance(n, Gsk.ContainerNode):
        for i in range(n.get_n_children()):
            walk(n.get_child(i), dx, dy, op, out, path, sx, sy)
        return
    if isinstance(n, Gsk.TransformNode):
        tr = n.get_transform()
        cat = tr.get_category() if tr else Gsk.TransformCategory.IDENTITY
        if tr is None or cat == Gsk.TransformCategory.IDENTITY:
            walk(n.get_child(), dx, dy, op, out, path, sx, sy)
        elif cat == Gsk.TransformCategory.TWO_D_TRANSLATE if hasattr(Gsk.TransformCategory, 'TWO_D_TRANSLATE') else False:
            tx, ty = tr.to_translate()
            walk(n.get_child(), dx + tx, dy + ty, op, out, path, sx, sy)
        else:
            try:
                tx, ty = tr.to_translate()
                walk(n.get_child(), dx + tx, dy + ty, op, out, path, sx, sy)
                return
            except Exception:
                pass
            try:
                a = tr.to_affine()
                out.append({'t': 'transform', 'affine': list(a), 'at': [dx, dy], 'cat': str(cat)})
                walk(n.get_child(), dx + a[2], dy + a[3], op, out, path + ['scaled %.4f %.4f' % (a[0], a[1])], sx * a[0], sy * a[1])
            except Exception as ex:
                out.append({'t': 'transform?', 'err': str(ex), 'cat': str(cat), 'str': tr.to_string()})
                walk(n.get_child(), dx, dy, op, out, path + ['transform ' + tr.to_string()], sx, sy)
        return
    if isinstance(n, Gsk.OpacityNode):
        walk(n.get_child(), dx, dy, op * n.get_opacity(), out, path + ['opacity %.3f' % n.get_opacity()], sx, sy)
        return
    if isinstance(n, Gsk.RoundedClipNode):
        c = rr(n.get_clip(), dx, dy)
        walk(n.get_child(), dx, dy, op, out, path + ['rclip %s %s' % (c['rect'], c['radii'][0])], sx, sy)
        return
    if isinstance(n, Gsk.ClipNode):
        walk(n.get_child(), dx, dy, op, out, path + ['clip %s' % rect(n.get_clip(), dx, dy)], sx, sy)
        return
    e = {'t': name, 'op': round(op, 4)}
    if path:
        e['in'] = list(path)
    if isinstance(n, Gsk.ColorNode):
        e.update(rect=rect(n.get_bounds(), dx, dy), color=col(n.get_color()), colorf=colf(n.get_color()))
    elif isinstance(n, Gsk.BorderNode):
        o = rr(n.get_outline(), dx, dy)
        e.update(outline=o, widths=[round(w, 4) for w in n.get_widths()], colors=[col(n.get_colors()[i]) for i in range(4)])
    elif isinstance(n, Gsk.OutsetShadowNode):
        e.update(outline=rr(n.get_outline(), dx, dy), color=col(n.get_color()), dx=n.get_dx(), dy=n.get_dy(),
                 spread=n.get_spread(), blur=n.get_blur_radius())
    elif isinstance(n, Gsk.InsetShadowNode):
        e.update(outline=rr(n.get_outline(), dx, dy), color=col(n.get_color()), dx=n.get_dx(), dy=n.get_dy(),
                 spread=n.get_spread(), blur=n.get_blur_radius())
    elif isinstance(n, Gsk.TextNode):
        off = n.get_offset()
        f = n.get_font()
        try:
            fd = f.describe().to_string()
        except Exception:
            fd = None
        e.update(color=col(n.get_color()), font=fd, offset=[round(off.x + dx, 3), round(off.y + dy, 3)],
                 bounds=rect(n.get_bounds(), dx, dy), glyphs=n.get_num_glyphs())
    elif isinstance(n, (Gsk.LinearGradientNode,)):
        stops = n.get_color_stops()
        e.update(rect=rect(n.get_bounds(), dx, dy), start=[n.get_start().x + dx, n.get_start().y + dy],
                 end=[n.get_end().x + dx, n.get_end().y + dy], stops=[[round(s.offset, 4), col(s.color)] for s in stops])
    elif hasattr(Gsk, 'StrokeNode') and isinstance(n, Gsk.StrokeNode):
        st = n.get_stroke()
        e.update(bounds=rect(n.get_bounds(), dx, dy), path=n.get_path().to_string(), line_width=st.get_line_width(),
                 cap=str(st.get_line_cap()), join=str(st.get_line_join()))
        walk(n.get_child(), dx, dy, op, out, path + ['stroke-source'], sx, sy)
    elif hasattr(Gsk, 'FillNode') and isinstance(n, Gsk.FillNode):
        e.update(bounds=rect(n.get_bounds(), dx, dy), path=n.get_path().to_string(), rule=str(n.get_fill_rule()))
        walk(n.get_child(), dx, dy, op, out, path + ['fill-source'], sx, sy)
    elif hasattr(Gsk, 'MaskNode') and isinstance(n, Gsk.MaskNode):
        e.update(bounds=rect(n.get_bounds(), dx, dy), mode=str(n.get_mask_mode()))
        walk(n.get_source(), dx, dy, op, out, path + ['mask-source'], sx, sy)
        walk(n.get_mask(), dx, dy, op, out, path + ['mask'], sx, sy)
    elif isinstance(n, Gsk.ColorMatrixNode):
        e.update(bounds=rect(n.get_bounds(), dx, dy))
        walk(n.get_child(), dx, dy, op, out, path + ['colormatrix'], sx, sy)
    elif isinstance(n, (Gsk.TextureNode,)) or (hasattr(Gsk, 'TextureScaleNode') and isinstance(n, Gsk.TextureScaleNode)):
        tex = n.get_texture()
        e.update(bounds=rect(n.get_bounds(), dx, dy), tex=[tex.get_width(), tex.get_height()])
    elif hasattr(Gsk, 'DebugNode') and isinstance(n, Gsk.DebugNode):
        walk(n.get_child(), dx, dy, op, out, path, sx, sy)
        return
    elif isinstance(n, Gsk.CrossFadeNode):
        e.update(progress=n.get_progress())
        walk(n.get_start_child(), dx, dy, op, out, path + ['xfade-start'], sx, sy)
        walk(n.get_end_child(), dx, dy, op, out, path + ['xfade-end'], sx, sy)
    elif isinstance(n, Gsk.BlendNode):
        walk(n.get_bottom_child(), dx, dy, op, out, path + ['blend-bottom'], sx, sy)
        walk(n.get_top_child(), dx, dy, op, out, path + ['blend-top'], sx, sy)
    else:
        try:
            e.update(bounds=rect(n.get_bounds(), dx, dy))
        except Exception:
            pass
        for getter in ('get_child',):
            if hasattr(n, getter):
                try:
                    walk(getattr(n, getter)(), dx, dy, op, out, path + [name], sx, sy)
                except Exception:
                    pass
    out.append(e)


def items(path):
    data = open(path, 'rb').read()
    if data.startswith(b'(no node)'):
        return []
    node = Gsk.RenderNode.deserialize(GLib.Bytes.new(data), None, None)
    out = []
    walk(node, 0, 0, 1.0, out, [])
    return out


if __name__ == '__main__':
    for p in sys.argv[1:]:
        for e in items(p):
            print(json.dumps(e))
