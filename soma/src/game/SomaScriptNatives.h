#ifndef SOMA_SCRIPT_NATIVES_H
#define SOMA_SCRIPT_NATIVES_H

#include <angelscript.h>
#include <set>
#include <string>

void RegisterSomaScriptNatives(asIScriptEngine *apEngine);
void RegisterSomaScriptStrings(asIScriptEngine *apEngine);
void RegisterSomaScriptArrayExtras(asIScriptEngine *apEngine);

void RegisterSomaScriptLuxNatives(asIScriptEngine *apEngine);
void SomaRegisterGlobalEngineBlock(asIScriptEngine *apEngine);
size_t SomaScriptGenBindingCount();
void (*SomaScriptGenBindingFunc(size_t alIdx))(asIScriptGeneric *);

std::multiset<std::string> &SomaStringSetOf(void *apSet);

#endif // SOMA_SCRIPT_NATIVES_H
