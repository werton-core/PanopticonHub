import ctypes
import struct
import sys
from ctypes import wintypes

RT_ICON = 3
RT_GROUP_ICON = 14

kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
kernel32.BeginUpdateResourceW.argtypes = [wintypes.LPCWSTR, wintypes.BOOL]
kernel32.BeginUpdateResourceW.restype = wintypes.HANDLE
kernel32.UpdateResourceW.argtypes = [
    wintypes.HANDLE,
    ctypes.c_void_p,
    ctypes.c_void_p,
    wintypes.WORD,
    ctypes.c_char_p,
    wintypes.DWORD,
]
kernel32.UpdateResourceW.restype = wintypes.BOOL
kernel32.EndUpdateResourceW.argtypes = [wintypes.HANDLE, wintypes.BOOL]
kernel32.EndUpdateResourceW.restype = wintypes.BOOL


def read_icon(path):
    data = open(path, "rb").read()
    reserved, kind, count = struct.unpack_from("<HHH", data, 0)
    if reserved != 0 or kind != 1 or count < 1:
        raise SystemExit("Invalid .ico file")
    entries, images = [], []
    offset = 6
    for _ in range(count):
        w, h, colors, pad, planes, bpp, size, img = struct.unpack_from("<BBBBHHII", data, offset)
        offset += 16
        if img + size > len(data):
            raise SystemExit("Truncated .ico file")
        entries.append((w, h, colors, pad, planes, bpp, size))
        images.append(data[img : img + size])
    return entries, images


def group_icon(entries):
    data = struct.pack("<HHH", 0, 1, len(entries))
    for index, (w, h, colors, pad, planes, bpp, size) in enumerate(entries):
        data += struct.pack("<BBBBHHIH", w, h, colors, pad, planes, bpp, size, index + 1)
    return data


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: embed-icon.py <exe> <ico>")
    exe, ico = sys.argv[1], sys.argv[2]
    entries, images = read_icon(ico)
    group = group_icon(entries)
    update = kernel32.BeginUpdateResourceW(exe, False)
    if not update:
        raise SystemExit("BeginUpdateResourceW failed: %d" % ctypes.get_last_error())
    try:
        for index, image in enumerate(images):
            if not kernel32.UpdateResourceW(
                update, ctypes.c_void_p(RT_ICON), ctypes.c_void_p(index + 1), 0, image, len(image)
            ):
                raise OSError("UpdateResource RT_ICON failed: %d" % ctypes.get_last_error())
        for group_id in (1, 204):
            if not kernel32.UpdateResourceW(
                update, ctypes.c_void_p(RT_GROUP_ICON), ctypes.c_void_p(group_id), 0, group, len(group)
            ):
                raise OSError("UpdateResource RT_GROUP_ICON failed: %d" % ctypes.get_last_error())
    except OSError:
        kernel32.EndUpdateResourceW(update, True)
        raise
    if not kernel32.EndUpdateResourceW(update, False):
        raise SystemExit("EndUpdateResourceW failed: %d" % ctypes.get_last_error())
    print("icon embedded: %d images, groups 1 and 204" % len(images))


if __name__ == "__main__":
    main()
