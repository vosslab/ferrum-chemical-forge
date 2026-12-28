"""Independent SVG layer extraction and rasterization for reaction audits."""

# Standard Library
import copy
import functools
import xml.etree.ElementTree
from collections.abc import Mapping

# PIP3 modules
import cv2
import numpy
import resvg_py


# ============================================
@functools.lru_cache(maxsize=48)
def _svg_mask(svg: str, composite: bool) -> numpy.ndarray:
	"""Rasterize actual SVG outlines in-process, caching repeated static layers."""
	png = resvg_py.svg_to_bytes(svg_string=svg, skip_system_fonts=True)
	image = cv2.imdecode(numpy.frombuffer(png, numpy.uint8), cv2.IMREAD_UNCHANGED)
	if image is None:
		raise ValueError("independent SVG rasterization produced no image")
	if image.ndim != 3 or image.shape[2] not in {3, 4}:
		raise ValueError("independent SVG rasterization has unsupported channels")
	if composite and image.shape[2] == 4:
		result = (image[:, :, 3] > 8) & (numpy.min(image[:, :, :3], axis=2) < 245)
	elif composite:
		result = numpy.min(image[:, :, :3], axis=2) < 245
	elif image.shape[2] == 4:
		result = image[:, :, 3] > 8
	else:
		result = numpy.any(image[:, :, :3] < 245, axis=2)
	return result


# ============================================
def raster(root: xml.etree.ElementTree.Element, composite: bool = False) -> numpy.ndarray:
	"""Rasterize only producer SVG paths through an independent SVG engine."""
	svg = xml.etree.ElementTree.tostring(root, encoding="unicode")
	return _svg_mask(svg, composite)


# ============================================
def standalone(root: xml.etree.ElementTree.Element,
			groups: list[xml.etree.ElementTree.Element]) -> xml.etree.ElementTree.Element:
	"""Make a transparent layer SVG from actual serialized source-order groups."""
	result = xml.etree.ElementTree.Element(root.tag, dict(root.attrib))
	for group in groups:
		result.append(copy.deepcopy(group))
	return result


# ============================================
def core_layer(root: xml.etree.ElementTree.Element, group: xml.etree.ElementTree.Element,
		atom: Mapping[str, object]) -> xml.etree.ElementTree.Element:
	"""Isolate the attachment glyph or centered entity name, excluding decorations."""
	layer = standalone(root, [group])
	if len(layer[0]) != 1:
		raise ValueError("atom batch must have one label root")
	label = layer[0][0]
	count = atom.get("core_glyphs", 1)
	if len(label) < count:
		raise ValueError("atom batch has too few core outline paths")
	del label[count:]
	if count == 1:
		return layer

	letters = list(label)
	options = {"first": letters[:1], "last": letters[-1:], "center": letters}
	declared = atom.get("entity_attachment")
	if declared is not None and declared not in options:
		raise ValueError(f"{atom['id']}: invalid entity attachment {declared}")
	# Older captures supply only the anchor. Try the two terminal letters and
	# the entire name. A centered even-length name can land between letters.
	attachments = [declared] if declared is not None else options.keys()
	for attachment in attachments:
		label[:] = options[attachment]
		mask = raster(layer)
		left, top, width, height = cv2.boundingRect(mask.view(numpy.uint8))
		if width and height:
			dx = left + width / 2 - atom["position"]["x"]
			dy = top + height / 2 - atom["position"]["y"]
			# The measured raster bounds quantize each outline edge to a pixel.
			if max(abs(dx), abs(dy)) <= 1.0:
				return layer
	raise ValueError(f"{atom['id']}: entity attachment ink misses the sampled anchor")
