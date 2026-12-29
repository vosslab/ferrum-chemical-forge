"""Closed Qt boundary adapter for Rust-owned curved terminal arrows."""

# Standard Library
import dataclasses
import enum


#============================================
class TerminalArrowKind(enum.Enum):
	"""The supported Rust-owned curved terminal-arrow families."""

	ELECTRON = "electron"
	RETRO = "retro"
	NORMAL_REACTION = "curved-normal"

	@property
	def action_name(self) -> str:
		"""Return the distinct public QAction name for this closed kind."""
		if self is TerminalArrowKind.ELECTRON:
			return "Draw Curved Electron Arrow"
		if self is TerminalArrowKind.RETRO:
			return "Draw Curved Retro Arrow"
		return "Draw Curved Reaction Arrow"

	@property
	def description(self) -> str:
		"""Return the user-facing noun used in status and refusal text."""
		if self is TerminalArrowKind.ELECTRON:
			return "curved electron arrow"
		if self is TerminalArrowKind.RETRO:
			return "curved retro arrow"
		return "curved reaction arrow"

	@classmethod
	def from_line_tool_value(cls, value: str) -> "TerminalArrowKind":
		"""Map the public terminal-arrow tools into this closed Rust lifecycle."""
		if value == "draw_curved_electron_arrow":
			return cls.ELECTRON
		if value == "draw_curved_retro_arrow":
			return cls.RETRO
		if value == "draw_curved_reaction_arrow":
			return cls.NORMAL_REACTION
		raise ValueError(f"Ferrum terminal-arrow lifecycle does not support {value!r}")


#============================================
@dataclasses.dataclass(frozen=True, slots=True)
class TerminalArrowState:
	"""Qt-local point capture for one opaque Rust terminal-arrow operation."""

	kind: TerminalArrowKind
	points: tuple[tuple[float, float], ...] = ()

	def append(self, point: tuple[float, float]) -> "TerminalArrowState":
		"""Capture at most three authored points; Rust owns geometric refusal."""
		if len(self.points) >= 3:
			return self
		return dataclasses.replace(self, points=self.points + (point,))


#============================================
def is_native_error(error: Exception) -> bool:
	"""Identify a native terminal-arrow refusal."""
	import ferrum_qt.ferrum.engine as engine
	return type(error) is engine.CurvedTerminalArrowGestureError


#============================================
def needs_endpoint(state: TerminalArrowState, error: Exception) -> bool:
	"""Retain two-point authoring only for Rust's typed geometry correction route."""
	if len(state.points) != 2:
		return False
	import ferrum_qt.ferrum.engine as engine
	if not is_native_error(error):
		return False
	category = engine.CurvedTerminalArrowGestureCategory
	recovery = engine.CurvedTerminalArrowGestureRecovery
	return error.category in (
		category.collapsed_span, category.control_too_near_chord,
	) and error.recovery == recovery.change_geometry


#============================================
def refusal_message(kind: TerminalArrowKind, error: Exception) -> str:
	"""Map one exact native refusal to its closed actionable recovery wording."""
	import ferrum_qt.ferrum.engine as engine
	description = kind.description.capitalize()
	if is_native_error(error):
		category = engine.CurvedTerminalArrowGestureCategory
		if error.category in (
				category.collapsed_span, category.control_too_near_chord,
				category.exceeds_geometry_limit,
			):
			return f"{description} is unchanged. Choose a clearly curved, finite three-point gesture."
		if error.category in (category.stale_snapshot, category.session_conflict):
			return f"{description} is unchanged. Refresh the Rust view and start the tool again."
		return f"{description} is unchanged. Adjust the three points and try again."
	return f"{description} is unchanged. Restart the tool and try again."
