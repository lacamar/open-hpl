#include "SomaScriptNatives.h"
#include "RustSomaScriptS2.h"
#include "SomaImGui.h"
#include "SomaSound.h"
#include "SomaSoundscape.h"
#include "SomaSave.h"
#include "SomaLuxGame.h"
#include "SomaLuxEntity.h"
#include "SomaToneMapping.h"
#include "SomaPostEffects.h"
#include "SomaAgent.h"
#include "SomaCritter.h"

#include <map>

void RegisterSomaScriptNatives(asIScriptEngine *apEngine)
{
	OhplS2InstallHost();
	ohpl_s2_register_natives(apEngine);
}

void RegisterSomaScriptStrings(asIScriptEngine *apEngine)
{
	OhplS2InstallHost();
	ohpl_s2_register_strings(apEngine);
}

void RegisterSomaScriptArrayExtras(asIScriptEngine *apEngine)
{
	ohpl_s2_register_array_extras(apEngine);
}

static std::map<void *, std::multiset<std::string>> gmapStringSets;

std::multiset<std::string> &SomaStringSetOf(void *apSet) { return gmapStringSets[apSet]; }
