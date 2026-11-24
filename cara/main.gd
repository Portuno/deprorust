extends Control

var _hoy: VBoxContainer
var _archivo: VBoxContainer
var _perfil: VBoxContainer
var _vida: VBoxContainer
var _vida_lista: RichTextLabel
var _entidad_tipo: LineEdit
var _entidad_nombre: LineEdit
var _recuerdo: LineEdit
var _mision_nivel: LineEdit
var _mision_titulo: LineEdit
var _liga: VBoxContainer
var _liga_lista: RichTextLabel
var _liga_clase: LineEdit
var _liga_texto: LineEdit
var _titulo: Label
var _dia: Label
var _nota: LineEdit
var _estado: Label
var _historial: RichTextLabel
var _texto: LineEdit
var _lista: RichTextLabel
var _busqueda: LineEdit
var _dialogo: FileDialog
var _nombre_cuenta: Label
var _trato: LineEdit
var _nan_estado: Label
var _nan_clave: LineEdit
var _import_pid := -1
var _import_espera := 0.0
var _avance := "/tmp/deprocast-importar-avance.json"

func _ready() -> void:
	_armar()
	_mostrar("hoy")
	_abrir()
	var frase := OS.get_environment("DEPROCAST_FRASE")
	if frase != "":
		_texto.text = frase
		_al_enviar()
	if frase != "" or OS.get_environment("DEPROCAST_VOLCAR") == "1":
		var salida := FileAccess.open("/tmp/deprocast-cara-historial.json", FileAccess.WRITE)
		if salida:
			salida.store_string(JSON.stringify(_nucleo(["historial"])))
			salida.close()
		get_tree().quit()

func _armar() -> void:
	var fondo := ColorRect.new()
	fondo.color = Color("0f1012")
	fondo.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(fondo)

	var margen := MarginContainer.new()
	margen.set_anchors_preset(Control.PRESET_FULL_RECT)
	for lado in ["margin_left", "margin_right", "margin_top", "margin_bottom"]:
		margen.add_theme_constant_override(lado, 24)
	add_child(margen)

	var columna := VBoxContainer.new()
	columna.add_theme_constant_override("separation", 10)
	margen.add_child(columna)

	var marca := Label.new()
	marca.text = "DEPROCAST"
	marca.add_theme_font_size_override("font_size", 12)
	marca.add_theme_color_override("font_color", Color("c4a062"))
	columna.add_child(marca)

	var nav := HBoxContainer.new()
	nav.add_theme_constant_override("separation", 8)
	columna.add_child(nav)
	for par in [["Hoy", "hoy"], ["Archivo", "archivo"], ["Vida", "vida"], ["Liga", "liga"], ["Perfil", "perfil"]]:
		var boton := Button.new()
		boton.text = str(par[0])
		var destino := str(par[1])
		boton.pressed.connect(_mostrar.bind(destino))
		nav.add_child(boton)

	_estado = Label.new()
	_estado.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	columna.add_child(_estado)

	_hoy = _panel()
	_archivo = _panel()
	_perfil = _panel()
	_vida = _panel()
	_liga = _panel()
	columna.add_child(_hoy)
	columna.add_child(_archivo)
	columna.add_child(_vida)
	columna.add_child(_liga)
	columna.add_child(_perfil)

	_titulo = Label.new()
	_titulo.add_theme_font_size_override("font_size", 22)
	_titulo.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_hoy.add_child(_titulo)
	_dia = Label.new()
	_dia.add_theme_color_override("font_color", Color("9a9ca4"))
	_hoy.add_child(_dia)

	var fila_nota := HBoxContainer.new()
	fila_nota.add_theme_constant_override("separation", 8)
	_hoy.add_child(fila_nota)
	_nota = LineEdit.new()
	_nota.placeholder_text = "Nota del día"
	_nota.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_nota.text_submitted.connect(func(_t): _guardar_nota())
	fila_nota.add_child(_nota)
	var guardar_nota := Button.new()
	guardar_nota.text = "Anotar"
	guardar_nota.pressed.connect(_guardar_nota)
	fila_nota.add_child(guardar_nota)

	_historial = RichTextLabel.new()
	_historial.bbcode_enabled = true
	_historial.scroll_following = true
	_historial.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_historial.add_theme_color_override("default_color", Color("e6e6e8"))
	_hoy.add_child(_historial)

	var fila := HBoxContainer.new()
	fila.add_theme_constant_override("separation", 8)
	_hoy.add_child(fila)
	_texto = LineEdit.new()
	_texto.placeholder_text = "Escribí"
	_texto.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_texto.text_submitted.connect(func(_t): _al_enviar())
	fila.add_child(_texto)
	var enviar := Button.new()
	enviar.text = "Enviar"
	enviar.pressed.connect(_al_enviar)
	fila.add_child(enviar)

	var fila_buscar := HBoxContainer.new()
	fila_buscar.add_theme_constant_override("separation", 8)
	_archivo.add_child(fila_buscar)
	_busqueda = LineEdit.new()
	_busqueda.placeholder_text = "Buscar en el archivo"
	_busqueda.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_busqueda.text_submitted.connect(func(_t): _buscar_archivo())
	fila_buscar.add_child(_busqueda)
	var buscar := Button.new()
	buscar.text = "Buscar"
	buscar.pressed.connect(_buscar_archivo)
	fila_buscar.add_child(buscar)
	var guardar_pieza := Button.new()
	guardar_pieza.text = "Guardar nota"
	guardar_pieza.pressed.connect(_al_archivo)
	fila_buscar.add_child(guardar_pieza)
	var abrir_archivo := Button.new()
	abrir_archivo.text = "Abrir archivo"
	abrir_archivo.pressed.connect(_elegir_archivo)
	fila_buscar.add_child(abrir_archivo)
	_dialogo = FileDialog.new()
	_dialogo.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	_dialogo.access = FileDialog.ACCESS_FILESYSTEM
	_dialogo.filters = PackedStringArray(["*.txt,*.md,*.markdown ; Texto", "*.json ; Estado Deprocast"])
	_dialogo.title = "Abrir en el archivo"
	_dialogo.file_selected.connect(_archivo_elegido)
	add_child(_dialogo)

	_lista = RichTextLabel.new()
	_lista.bbcode_enabled = true
	_lista.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_lista.add_theme_color_override("default_color", Color("e6e6e8"))
	_archivo.add_child(_lista)

	var encabezado := Label.new()
	encabezado.text = "Perfil"
	encabezado.add_theme_font_size_override("font_size", 22)
	_perfil.add_child(encabezado)
	var aclaracion := Label.new()
	aclaracion.text = "El nombre de la cuenta no se cambia acá. El trato es cómo se dirige a usted."
	aclaracion.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	aclaracion.add_theme_color_override("font_color", Color("9a9ca4"))
	_perfil.add_child(aclaracion)
	_nombre_cuenta = Label.new()
	_nombre_cuenta.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_perfil.add_child(_nombre_cuenta)

	var fila_trato := HBoxContainer.new()
	fila_trato.add_theme_constant_override("separation", 8)
	_perfil.add_child(fila_trato)
	var etiqueta := Label.new()
	etiqueta.text = "Trato"
	fila_trato.add_child(etiqueta)
	_trato = LineEdit.new()
	_trato.placeholder_text = "Lautaro"
	_trato.custom_minimum_size = Vector2(180, 0)
	_trato.text_submitted.connect(func(_t): _guardar_trato())
	fila_trato.add_child(_trato)
	var guardar := Button.new()
	guardar.text = "Guardar"
	guardar.pressed.connect(_guardar_trato)
	fila_trato.add_child(guardar)

	var nan_titulo := Label.new()
	nan_titulo.text = "NaN"
	nan_titulo.add_theme_font_size_override("font_size", 18)
	_perfil.add_child(nan_titulo)
	_nan_estado = Label.new()
	_nan_estado.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_nan_estado.add_theme_color_override("font_color", Color("9a9ca4"))
	_perfil.add_child(_nan_estado)
	var fila_nan := HBoxContainer.new()
	fila_nan.add_theme_constant_override("separation", 8)
	_perfil.add_child(fila_nan)
	_nan_clave = LineEdit.new()
	_nan_clave.placeholder_text = "Clave de NaN"
	_nan_clave.secret = true
	_nan_clave.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_nan.add_child(_nan_clave)
	var vincular := Button.new()
	vincular.text = "Vincular"
	vincular.pressed.connect(_vincular_nan)
	fila_nan.add_child(vincular)
	var olvidar := Button.new()
	olvidar.text = "Quitar"
	olvidar.pressed.connect(_olvidar_nan)
	fila_nan.add_child(olvidar)

	var vida_titulo := Label.new()
	vida_titulo.text = "Vida"
	vida_titulo.add_theme_font_size_override("font_size", 22)
	_vida.add_child(vida_titulo)
	_vida_lista = RichTextLabel.new()
	_vida_lista.bbcode_enabled = true
	_vida_lista.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_vida_lista.add_theme_color_override("default_color", Color("e6e6e8"))
	_vida.add_child(_vida_lista)
	var fila_entidad := HBoxContainer.new()
	fila_entidad.add_theme_constant_override("separation", 8)
	_vida.add_child(fila_entidad)
	_entidad_tipo = LineEdit.new()
	_entidad_tipo.placeholder_text = "persona"
	_entidad_tipo.custom_minimum_size = Vector2(120, 0)
	fila_entidad.add_child(_entidad_tipo)
	_entidad_nombre = LineEdit.new()
	_entidad_nombre.placeholder_text = "Nombre"
	_entidad_nombre.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_entidad.add_child(_entidad_nombre)
	var alta := Button.new()
	alta.text = "Entidad"
	alta.pressed.connect(_alta_entidad)
	fila_entidad.add_child(alta)
	var fila_recuerdo := HBoxContainer.new()
	fila_recuerdo.add_theme_constant_override("separation", 8)
	_vida.add_child(fila_recuerdo)
	_recuerdo = LineEdit.new()
	_recuerdo.placeholder_text = "Un recuerdo"
	_recuerdo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_recuerdo.add_child(_recuerdo)
	var guardar_recuerdo := Button.new()
	guardar_recuerdo.text = "Recordar"
	guardar_recuerdo.pressed.connect(_guardar_recuerdo)
	fila_recuerdo.add_child(guardar_recuerdo)
	var fila_mision := HBoxContainer.new()
	fila_mision.add_theme_constant_override("separation", 8)
	_vida.add_child(fila_mision)
	_mision_nivel = LineEdit.new()
	_mision_nivel.placeholder_text = "primaria"
	_mision_nivel.custom_minimum_size = Vector2(120, 0)
	fila_mision.add_child(_mision_nivel)
	_mision_titulo = LineEdit.new()
	_mision_titulo.placeholder_text = "Misión"
	_mision_titulo.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_mision.add_child(_mision_titulo)
	var fijar := Button.new()
	fijar.text = "Fijar"
	fijar.pressed.connect(_fijar_mision)
	fila_mision.add_child(fijar)

	var liga_titulo := Label.new()
	liga_titulo.text = "Liga"
	liga_titulo.add_theme_font_size_override("font_size", 22)
	_liga.add_child(liga_titulo)
	_liga_lista = RichTextLabel.new()
	_liga_lista.bbcode_enabled = true
	_liga_lista.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_liga_lista.add_theme_color_override("default_color", Color("e6e6e8"))
	_liga.add_child(_liga_lista)
	var fila_liga := HBoxContainer.new()
	fila_liga.add_theme_constant_override("separation", 8)
	_liga.add_child(fila_liga)
	_liga_clase = LineEdit.new()
	_liga_clase.placeholder_text = "buscador"
	_liga_clase.custom_minimum_size = Vector2(120, 0)
	fila_liga.add_child(_liga_clase)
	_liga_texto = LineEdit.new()
	_liga_texto.placeholder_text = "Encargo"
	_liga_texto.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	fila_liga.add_child(_liga_texto)
	var boton_forjar := Button.new()
	boton_forjar.text = "Forjar"
	boton_forjar.pressed.connect(_forjar)
	fila_liga.add_child(boton_forjar)
	var boton_publicar := Button.new()
	boton_publicar.text = "Publicar"
	boton_publicar.pressed.connect(_publicar)
	fila_liga.add_child(boton_publicar)
	var boton_tick := Button.new()
	boton_tick.text = "Tick"
	boton_tick.pressed.connect(_tick)
	fila_liga.add_child(boton_tick)

func _cargar_vida() -> void:
	var entidades := _nucleo(["entidades"])
	var recuerdos := _nucleo(["memoria"])
	var misiones := _nucleo(["misiones"])
	_vida_lista.clear()
	_vida_lista.append_text("[color=#c4a062][b]Entidades[/b][/color] [color=#9a9ca4]últimas[/color]\n")
	for e in entidades.get("entidades", []):
		_vida_lista.append_text("%s · %s\n" % [str(e.get("tipo", "")), str(e.get("nombre", ""))])
	_vida_lista.append_text("\n[color=#c4a062][b]Memoria[/b][/color] [color=#9a9ca4]últimas[/color]\n")
	for r in recuerdos.get("recuerdos", []):
		_vida_lista.append_text("%s · %s\n" % [str(r.get("tipo", "")), str(r.get("texto", ""))])
	_vida_lista.append_text("\n[color=#c4a062][b]Misiones[/b][/color] [color=#9a9ca4]abiertas[/color]\n")
	for m in misiones.get("misiones", []):
		_vida_lista.append_text("%s · %s\n" % [str(m.get("nivel", "")), str(m.get("titulo", ""))])

func _alta_entidad() -> void:
	var nombre := _entidad_nombre.text.strip_edges()
	if nombre == "":
		_aviso("La entidad necesita nombre.", true)
		return
	var tipo := _entidad_tipo.text.strip_edges()
	if tipo == "":
		tipo = "persona"
	var args: PackedStringArray = ["entidad", "--tipo", tipo, "--texto", nombre]
	var respuesta := _nucleo(args)
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo guardar la entidad.")), true)
		return
	_entidad_nombre.text = ""
	_aviso("Quedó %s." % str(respuesta.get("nombre", nombre)), false)
	_cargar_vida()

func _guardar_recuerdo() -> void:
	var texto := _recuerdo.text.strip_edges()
	if texto == "":
		return
	var respuesta := _nucleo(["recordar", "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo guardar el recuerdo.")), true)
		return
	_recuerdo.text = ""
	_aviso("Quedó en la memoria.", false)
	_cargar_vida()

func _fijar_mision() -> void:
	var titulo := _mision_titulo.text.strip_edges()
	if titulo == "":
		return
	var nivel := _mision_nivel.text.strip_edges()
	if nivel == "":
		nivel = "primaria"
	var respuesta := _nucleo(["mision", "--nivel", nivel, "--texto", titulo])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo fijar la misión.")), true)
		return
	_mision_titulo.text = ""
	_aviso("Quedó la misión.", false)
	_cargar_vida()

func _cargar_liga() -> void:
	var fichas := _nucleo(["roster"])
	var tareas := _nucleo(["tareas"])
	_liga_lista.clear()
	_liga_lista.append_text("[color=#c4a062][b]Roster[/b][/color]\n")
	for f in fichas.get("fichas", []):
		_liga_lista.append_text("%s · %s · %s\n" % [str(f.get("id", "")), str(f.get("clase", "")), str(f.get("estado", ""))])
	_liga_lista.append_text("\n[color=#c4a062][b]Bus[/b][/color]\n")
	for t in tareas.get("tareas", []):
		_liga_lista.append_text("#%s · %s · %s\n" % [str(t.get("id", "")), str(t.get("clase", "")), str(t.get("estado", ""))])

func _forjar() -> void:
	var clase := _liga_clase.text.strip_edges()
	if clase == "":
		clase = "buscador"
	var respuesta := _nucleo(["forjar", "--clase", clase])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo forjar.")), true)
		return
	_aviso("Quedó %s." % str(respuesta.get("id", "")), false)
	_cargar_liga()

func _publicar() -> void:
	var clase := _liga_clase.text.strip_edges()
	if clase == "":
		clase = "buscador"
	var texto := _liga_texto.text.strip_edges()
	var respuesta := _nucleo(["publicar", "--clase", clase, "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo publicar.")), true)
		return
	_liga_texto.text = ""
	_aviso("Quedó en el bus.", false)
	_cargar_liga()

func _tick() -> void:
	var respuesta := _nucleo(["tick"])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "El tick no corrió.")), true)
		return
	var eventos: Array = respuesta.get("eventos", [])
	if eventos.is_empty():
		_aviso("Tick sin novedades.", false)
	else:
		_aviso(str(eventos[0].get("texto", "Tick.")), false)
	_cargar_liga()

func _panel() -> VBoxContainer:
	var panel := VBoxContainer.new()
	panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	panel.add_theme_constant_override("separation", 8)
	return panel

func _mostrar(cual: String) -> void:
	_hoy.visible = cual == "hoy"
	_archivo.visible = cual == "archivo"
	_vida.visible = cual == "vida"
	_liga.visible = cual == "liga"
	_perfil.visible = cual == "perfil"
	if cual == "archivo":
		_buscar_archivo()
	if cual == "vida":
		_cargar_vida()
	if cual == "liga":
		_cargar_liga()
	if cual == "perfil":
		_cargar_perfil()
	if cual == "hoy":
		_texto.grab_focus()

func _abrir() -> void:
	var abierto := _nucleo(["abrir"])
	if not bool(abierto.get("ok", false)):
		_aviso(str(abierto.get("error", "No pude abrir el espacio.")), true)
		return
	_titulo.text = str(abierto.get("trato", "Lautaro"))
	_cargar_dia()
	_pintar(_nucleo(["historial"]))
	_nucleo(["rutinas"])
	_pintar(_nucleo(["historial"]))
	_cargar_dia()
	_aviso("", false)

func _cargar_dia() -> void:
	var hoy := _nucleo(["dia"])
	if bool(hoy.get("ok", false)):
		var lineas: PackedStringArray = []
		lineas.append(str(hoy.get("titulo", "")))
		for evento in hoy.get("agenda", []):
			lineas.append(str(evento))
		_dia.text = "\n".join(lineas)
		_nota.text = str(hoy.get("nota", ""))

func _cargar_perfil() -> void:
	var dato := _nucleo(["perfil"])
	if not bool(dato.get("ok", false)):
		_aviso(str(dato.get("error", "No pude abrir el perfil.")), true)
		return
	_nombre_cuenta.text = str(dato.get("nombre", ""))
	_trato.text = str(dato.get("trato", "Lautaro"))
	_titulo.text = _trato.text
	if bool(dato.get("nan", false)):
		_nan_estado.text = "NaN está vinculado. La clave queda en el espacio y no se muestra."
	else:
		_nan_estado.text = "NaN no está vinculado. Pegá la clave y apretá Vincular."

func _guardar_nota() -> void:
	var respuesta := _nucleo(["dia", "--texto", _nota.text])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo anotar el día.")), true)
		return
	_aviso("Quedó la nota del día.", false)

func _guardar_trato() -> void:
	var texto := _trato.text.strip_edges()
	if texto == "":
		_aviso("El trato está vacío.", true)
		return
	var respuesta := _nucleo(["trato", "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo guardar el trato.")), true)
		return
	_trato.text = str(respuesta.get("trato", texto))
	_titulo.text = _trato.text
	_aviso("A partir de ahora se dirige a usted como %s." % _trato.text, false)

func _vincular_nan() -> void:
	var clave := _nan_clave.text.strip_edges()
	if clave == "":
		_aviso("Falta la clave de NaN.", true)
		return
	OS.set_environment("DEPROCAST_NAN_CLAVE", clave)
	var respuesta := _nucleo(["nan", "vincular"])
	OS.set_environment("DEPROCAST_NAN_CLAVE", "")
	_nan_clave.text = ""
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo vincular NaN.")), true)
		return
	_cargar_perfil()
	_aviso("NaN quedó vinculado.", false)

func _olvidar_nan() -> void:
	var respuesta := _nucleo(["nan", "olvidar"])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo quitar NaN.")), true)
		return
	_cargar_perfil()
	_aviso("NaN quedó desvinculado.", false)

func _al_enviar() -> void:
	var texto := _texto.text.strip_edges()
	if texto == "":
		return
	_aviso("…", false)
	var respuesta := _nucleo(["decir", "--texto", texto])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo enviar.")), true)
		return
	_texto.text = ""
	_aviso("", false)
	_pintar(_nucleo(["historial"]))

func _elegir_archivo() -> void:
	_dialogo.popup_centered_ratio(0.6)

func _process(delta: float) -> void:
	if _import_pid < 0:
		return
	_import_espera += delta
	if _import_espera < 0.4:
		return
	_import_espera = 0.0
	var dato := _leer_avance()
	var corriendo := OS.is_process_running(_import_pid)
	if dato.is_empty():
		if not corriendo:
			_import_pid = -1
			_aviso("El núcleo no respondió la importación.", true)
		return
	if bool(dato.get("listo", false)) or not corriendo:
		_import_pid = -1
		if bool(dato.get("ok", false)):
			_aviso("Entró el estado: %s filas." % str(dato.get("filas", "")), false)
			_buscar_archivo()
			_cargar_vida()
		else:
			_aviso(str(dato.get("error", "No se pudo importar el estado.")), true)
	else:
		_aviso("Importando %s · %s filas…" % [str(dato.get("tabla", "")), str(dato.get("filas", ""))], false)

func _archivo_elegido(ruta: String) -> void:
	if ruta.get_extension().to_lower() == "json":
		_empezar_importar(ruta)
		return
	var respuesta := _nucleo(["ingerir", "--archivo", ruta])
	if not bool(respuesta.get("ok", false)):
		_aviso(str(respuesta.get("error", "No se pudo abrir el archivo.")), true)
		return
	var piezas: Array = respuesta.get("piezas", [])
	_aviso("Entraron %s piezas." % str(piezas.size()), false)
	_buscar_archivo()

func _al_archivo() -> void:
	var texto := _busqueda.text.strip_edges()
	if texto == "":
		texto = _texto.text.strip_edges()
	if texto == "":
		_aviso("Escribí la nota en Buscar, o en Hoy.", true)
		return
	var pieza := _nucleo(["ingerir", "--texto", texto])
	if not bool(pieza.get("ok", false)):
		_aviso(str(pieza.get("error", "No se pudo guardar en el archivo.")), true)
		return
	_busqueda.text = ""
	_aviso("Quedó en el archivo [#%s]." % str(pieza.get("id", "")), false)
	_buscar_archivo()

func _buscar_archivo() -> void:
	var consulta := _busqueda.text.strip_edges()
	var args: PackedStringArray = ["listar"]
	if consulta != "":
		args.append("--texto")
		args.append(consulta)
	var dato := _nucleo(args)
	_lista.clear()
	if not bool(dato.get("ok", false)):
		_lista.append_text(str(dato.get("error", "No pude leer el archivo.")))
		return
	var piezas: Array = dato.get("piezas", [])
	if piezas.is_empty():
		_lista.append_text("[color=#9a9ca4]El archivo está vacío.[/color]")
		return
	for p in piezas:
		_lista.append_text("[color=#c4a062][b]%s[/b] [#%s] · %s · %s[/color]\n%s\n\n" % [str(p.get("titulo", "")), str(p.get("id", "")), str(p.get("fuente", "")), str(p.get("nivel", "")), str(p.get("extracto", ""))])

func _pintar(dato: Dictionary) -> void:
	_historial.clear()
	if not bool(dato.get("ok", false)):
		_historial.append_text(str(dato.get("error", "No pude leer el historial.")))
		return
	var mensajes: Array = dato.get("mensajes", [])
	if mensajes.is_empty():
		_historial.append_text("[color=#9a9ca4]Todavía no hay turnos.[/color]")
		return
	for m in mensajes:
		var rol := str(m.get("rol", ""))
		var quien := _titulo.text if rol == "operador" else "Mastropiero"
		var color := "#e6e6e8" if rol == "operador" else "#c4a062"
		_historial.append_text("[color=%s][b]%s[/b][/color]\n%s\n\n" % [color, quien, str(m.get("texto", ""))])

func _empezar_importar(ruta: String) -> void:
	if _import_pid >= 0 and OS.is_process_running(_import_pid):
		_aviso("Ya estoy importando.", true)
		return
	var bin := _ruta_nucleo()
	if bin == "":
		_aviso("No está el núcleo. En nucleo/, corré cargo build.", true)
		return
	if FileAccess.file_exists(_avance):
		DirAccess.remove_absolute(_avance)
	_import_pid = OS.create_process(bin, PackedStringArray(["importar", "--archivo", ruta, "--avance", _avance, "--forzar"]), false)
	_import_espera = 0.0
	if _import_pid < 0:
		_aviso("No pude arrancar la importación.", true)
		return
	_aviso("Importando el estado…", false)

func _leer_avance() -> Dictionary:
	if not FileAccess.file_exists(_avance):
		return {}
	var archivo := FileAccess.open(_avance, FileAccess.READ)
	if archivo == null:
		return {}
	var dato = JSON.parse_string(archivo.get_as_text())
	if typeof(dato) != TYPE_DICTIONARY:
		return {}
	return dato

func _aviso(texto: String, error: bool) -> void:
	_estado.text = texto
	_estado.add_theme_color_override("font_color", Color("d27272") if error else Color("c4a062"))

func _nucleo(args: PackedStringArray) -> Dictionary:
	var bin := _ruta_nucleo()
	if bin == "":
		return {"ok": false, "error": "No está el núcleo. En nucleo/, corré cargo build."}
	var salida: Array = []
	var codigo := OS.execute(bin, args, salida, true)
	var texto := ""
	for linea in salida:
		if texto != "":
			texto += "\n"
		texto += str(linea)
	texto = texto.strip_edges()
	if texto == "":
		return {"ok": false, "error": "El núcleo no respondió (código %s)." % codigo}
	var dato = JSON.parse_string(texto)
	if typeof(dato) != TYPE_DICTIONARY:
		return {"ok": false, "error": texto}
	return dato

func _ruta_nucleo() -> String:
	var proyecto := ProjectSettings.globalize_path("res://")
	for relativo in ["../nucleo/target/debug/deprocast", "../nucleo/target/release/deprocast"]:
		var ruta: String = proyecto.path_join(relativo)
		if FileAccess.file_exists(ruta):
			return ruta
	return ""
