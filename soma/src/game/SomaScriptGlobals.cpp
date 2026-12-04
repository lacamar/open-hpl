#include "SomaLuxEntity.h"
#include "SomaScriptBind.h"
#include "SomaLux.h"
#include "SomaSave.h"
#include "SomaGlobalFuncsTable.h"
#include "SomaBase.h"
#include "SomaScriptNatives.h"
#include "SomaScriptRuntime.h"
#include "RustSomaScript.h"
#include "impl/RustEasArray.h"

#include <map>
#include <unordered_map>
#include <cstring>
#include <limits>
#include <sstream>

using namespace OhplGs6;

std::string gsSomaExecOutput;
int glSomaUnderwaterUsers = 0;
bool gbSomaUnderwaterEffects = false;
const tString &SomaCurrentLanguage();

tString SomaSerializeGlobalVars()
{
	return Call8([&](OhplGs6Sink8 s, void *c) { ohpl_gs6_serialize_vars(s, c); });
}

void SomaDeserializeGlobalVars(const tString &asData)
{
	ohpl_gs6_deserialize_vars(U(asData), asData.size());
}

tWString SomaParseString(const tWString &asText);

static bool IsClassOrDerived(asITypeInfo *apType, const tString &asClass)
{
	for (; apType; apType = apType->GetBaseType())
		if (asClass == apType->GetName())
			return true;
	return false;
}

static std::vector<cSomaLuxScriptable *> FindScriptables(const tString &asObject)
{
	std::vector<cSomaLuxScriptable *> vRet;
	const std::vector<cSomaLuxScriptable *> &vAll = cSomaLuxScriptable::GetAll();
	if (asObject.find('*') != tString::npos)
	{
		for (cSomaLuxScriptable *p : vAll)
			if (p->msScriptName.empty() == false && cString::MatchesWildcard(asObject, p->msScriptName))
				vRet.push_back(p);
		return vRet;
	}
	// msScriptName is set after construction, so a miss falls back to a scan and drops the index
	static std::unordered_multimap<tString, cSomaLuxScriptable *> mapByName;
	static uint64_t lVersion = ~0ull;
	if (lVersion != cSomaLuxScriptable::GetAllVersion())
	{
		mapByName.clear();
		for (cSomaLuxScriptable *p : vAll)
			if (p->msScriptName.empty() == false)
				mapByName.emplace(p->msScriptName, p);
		lVersion = cSomaLuxScriptable::GetAllVersion();
	}
	auto range = mapByName.equal_range(asObject);
	for (auto it = range.first; it != range.second; ++it)
		if (it->second->msScriptName == asObject)
			vRet.push_back(it->second);
	if (vRet.empty())
	{
		for (cSomaLuxScriptable *p : vAll)
			if (p->msScriptName == asObject)
				vRet.push_back(p);
		if (vRet.empty() == false)
			lVersion = ~0ull;
	}
	return vRet;
}

bool SomaRunGlobalFunc(const tString &asObject, const tString &asClass, const tString &asFunc)
{
	bool bFound = false;
	for (cSomaLuxScriptable *p : FindScriptables(asObject))
	{
		asIScriptObject *pScript = p->GetScript();
		if (pScript == NULL)
			continue;
		if (asClass != "" && IsClassOrDerived(pScript->GetObjectType(), asClass) == false)
			continue;
		if (p->Call("void " + asFunc + "()"))
			bFound = true;
	}
	cSomaLuxMap *pMap = cSomaLuxMap::GetCurrent();
	if (pMap && pMap->GetScript() && cString::MatchesWildcard(asObject, pMap->GetName()) &&
		(asClass == "" || IsClassOrDerived(pMap->GetScript()->GetObjectType(), asClass)))
		bFound = cSomaScriptRuntime::Get()->Call(pMap->GetScript(), "void " + asFunc + "()") || bFound;
	return bFound;
}

// Natives that need engine objects: resources, languages, the world
void SomaRegisterGlobalEngineBlock(asIScriptEngine *e)
{
	typedef const tString &S;
	SOMA_FUNC(e, "const tString &cLux_GetCurrentLanguage()", +[]() -> const tString & { return SomaCurrentLanguage(); });
	SOMA_FUNC(e, "tString cLux_GetDefaultGameLanguage()", +[]() { return tString("english.lang"); });
	SOMA_FUNC(e, "iEyeTracker@ cInput_GetEyeTracker()", +[]() -> void * { return NULL; });
	SOMA_FUNC(e, "const tWString& cLux_Translate(const tString &in asCat, const tString &in asEntry)",
			  +[](S c, S n) -> const tWString & { return gpSomaBase->mpEngine->GetResources()->Translate(c, n); });
	// cLanguageFile::TranslatePlatformSpecific: entry + platform suffix, else the plain entry
	SOMA_FUNC(e, "const tWString& cLux_TranslatePlatformSpecific(const tString &in asCat, const tString &in asEntry)",
			  +[](S c, S n) -> const tWString & { return gpSomaBase->mpEngine->GetResources()->Translate(c, n); });
	SOMA_FUNC(e, "bool cLux_HasTranslation(const tString &in asCat, const tString &in asEntry)",
			  +[](S c, S n) {
				  cLanguageFile *pLang = gpSomaBase->mpEngine->GetResources()->GetLanguageFile();
				  if (pLang == NULL)
					  return false;
				  return pLang->HasEntry(c, n);
			  });
	SOMA_FUNC(e, "tWString cLux_ParseString(const tWString&in asInput)", +[](const tWString &s) { return SomaParseString(s); });
	SOMA_FUNC(e, "cMaterial@ cResources_CreateMaterial(const tString&in asName)",
			  +[](S n) { return gpSomaBase->mpEngine->GetResources()->GetMaterialManager()->CreateMaterial(cString::SetFileExt(n, "mat")); });
	SOMA_FUNC(e, "void cResources_DestroyMaterial(cMaterial @apMaterial)",
			  +[](cMaterial *m) { if (m) gpSomaBase->mpEngine->GetResources()->GetMaterialManager()->Destroy(m); });
	SOMA_FUNC(e, "cMesh@ cResources_CreateMesh(const tString&in asName)",
			  +[](S n) {
				  cResources *pRes = gpSomaBase->mpEngine->GetResources();
				  tString sName = n;
				  // shipped .msh is the official binary format; load its source model
				  if (cString::GetFileExt(n) == "msh")
					  for (const char *sExt : {"dae", "fbx"})
						  if (pRes->GetFileSearcher()->GetFilePath(cString::SetFileExt(n, sExt)) != _W("")) {
							  sName = cString::SetFileExt(n, sExt);
							  break;
						  }
				  return pRes->GetMeshManager()->CreateMesh(sName);
			  });
	SOMA_FUNC(e, "void cResources_DestroyMesh(cMesh@ apMesh)",
			  +[](cMesh *m) { if (m) gpSomaBase->mpEngine->GetResources()->GetMeshManager()->Destroy(m); });
	SOMA_FUNC(e, "iTexture@ cResources_CreateTexture2D(const tString&in asName, bool abUseMipMaps)",
			  +[](S n, bool mip) { return gpSomaBase->mpEngine->GetResources()->GetTextureManager()->Create2D(n, mip); });
	SOMA_FUNC(e, "iTexture@ cResources_CreateTextureCubeMap(const tString&in asName, bool abUseMipMaps)",
			  +[](S n, bool mip) { return gpSomaBase->mpEngine->GetResources()->GetTextureManager()->CreateCubeMap(n, mip); });
	SOMA_METHOD(e, "cMeshEntity", "void SetDiffuseColorMul(const cColor&in aColor)", +[](cMeshEntity *m, const cColor &c) { m->SetColorMul(c); });
	SOMA_METHOD_NEW(e, "cMeshEntity", "const cColor& GetDiffuseColorMul()", +[](cMeshEntity *m) -> const cColor & {
		static const cColor gWhite(1, 1);
		return m->GetSubMeshEntityNum() > 0 ? m->GetSubMeshEntity(0)->GetColorMul() : gWhite;
	});
	SOMA_METHOD(e, "cMeshEntity", "int GetSubMeshEntityIndex(const tString &in asName)", +[](cMeshEntity *m, const tString &asName) -> int {
		for (int i = 0; i < m->GetSubMeshEntityNum(); ++i)
			if (m->GetSubMeshEntity(i)->GetName() == asName) return i;
		return -1;
	});
	SOMA_METHOD(e, "cWorld", "void GetSubMeshEntityInArea(array<cSubMeshEntity@> &inout avObjects, const cVector3f&in avMin, const cVector3f&in avMax)",
				+[](cWorld *w, OhplEasArray &a, const cVector3f &vMin, const cVector3f &vMax) {
					for (cMeshEntityIterator it : {w->GetStaticMeshEntityIterator(), w->GetDynamicMeshEntityIterator()})
						while (it.HasNext())
						{
							cMeshEntity *pMesh = it.Next();
							for (int i = 0; i < pMesh->GetSubMeshEntityNum(); ++i)
							{
								cSubMeshEntity *pSub = pMesh->GetSubMeshEntity(i);
								cBoundingVolume *pBV = pSub->GetBoundingVolume();
								if (cMath::CheckAABBIntersection(pBV->GetMin(), pBV->GetMax(), vMin, vMax))
									a.InsertLast(&pSub);
							}
						}
				});
}
