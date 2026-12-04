Patmos is licensed under the GNU General Public License version 3 or later
(GPL-3.0-or-later). That licence allows shipping the GPL build of mpv below.

libmpv-2.dll is installed next to patmos.exe. It is the shinchiro Windows
build 20261111 (mpv commit bcde6b93cc), with FFmpeg linked in. The same
release names FFmpeg commit cd4e96eb3.

mpv is licensed under the GNU General Public License version 2 or later.
The notice from the upstream source is mpv.txt. The full text is LICENSE.GPL
at https://github.com/mpv-player/mpv/blob/bcde6b93cc/LICENSE.GPL

FFmpeg in that build is configured with --enable-gpl and --enable-version3
(shinchiro/mpv-winbuild-cmake tag 20261111, packages/ffmpeg.cmake). Upstream
FFmpeg says --enable-gpl changes the licence to GPL version 2 or later, and
--enable-version3 selects version 3 when GPL parts are enabled. The full
text is COPYING.GPLv3 at
https://github.com/FFmpeg/FFmpeg/blob/cd4e96eb3/COPYING.GPLv3
