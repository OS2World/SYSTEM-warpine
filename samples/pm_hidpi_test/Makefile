# samples/pm_hidpi_test/Makefile
WATCOM_ROOT = $(CURDIR)/../../vendor/watcom
WCL386      = $(WATCOM_ROOT)/binl64/wcl386
RC          = $(WATCOM_ROOT)/binl64/wrc
INCLUDE     = $(WATCOM_ROOT)/h/os2;$(WATCOM_ROOT)/h

TARGET = pm_hidpi_test.exe

all: $(TARGET)

# The icon is written by make_icons.py from the documented format.
sizes.ico: make_icons.py
	python3 -I make_icons.py .

$(TARGET): pm_hidpi_test.c pm_hidpi_test.rc pm_hidpi_test.h sizes.ico
	INCLUDE="$(INCLUDE)" WATCOM=$(WATCOM_ROOT) PATH=$(WATCOM_ROOT)/binl64:$(PATH) \
	$(WCL386) -q -bt=os2 -l=os2v2_pm pm_hidpi_test.c
	INCLUDE="$(INCLUDE)" WATCOM=$(WATCOM_ROOT) PATH=$(WATCOM_ROOT)/binl64:$(PATH) \
	$(RC) -q -bt=os2 -i=$(WATCOM_ROOT)/h/os2 -i=$(WATCOM_ROOT)/h pm_hidpi_test.rc $(TARGET)

clean:
	rm -f *.exe *.obj *.o *.res *.err *.ico
