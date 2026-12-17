extends SceneTree
## Inspect mounted resources, since the UID cache can mention excluded files.

func _initialize() -> void:
	if not ResourceLoader.exists("res://main.tscn") or DirAccess.dir_exists_absolute("res://dev"):
		printerr("Expected a playable main scene and no development directory in the PCK.")
		quit(1)
		return
	quit()
