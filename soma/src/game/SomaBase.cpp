#include "SomaBase.h"
#include "RustSomaAgentS4.h"
#include "RustSomaHc.h"
#include "RustSomaSave.h"
#include "SomaPostEffects.h"
#include "SomaSound.h"
#include "SomaSoundscape.h"

#include <cstring>
#include <fnmatch.h>
#include "HpslTranspiler.h"
#include "SomaToneMapping.h"
#include "SomaLoaders.h"
#include "SomaFsb.h"
#include "SomaSplash.h"
#include "SomaLuxPlayer.h"
#include "SomaImGui.h"
#include "SomaScriptApi.h"
#include "SomaSave.h"
#include <algorithm>
#include <queue>
#include <tuple>
#include "SomaLuxEntity.h"
#include "SomaLux.h"
#include "impl/RustEasArray.h"
#include "SomaScriptRuntime.h"
#include "SomaLuxScriptable.h"
#include "SomaAgent.h"

#include "system/HeadlessControl.h"
#include "resources/GpuShaderManager.h"
#include "graphics/RendererDeferred.h"
#include "graphics/Graphics.h"
#include "graphics/GraphicsTypes.h"
#include "graphics/MaterialType.h"
#include "graphics/Texture.h"
#include "system/EngineDiagnostics.h"
#include "impl/MeshLoaderCollada.h"
#include "impl/MeshLoaderMSH.h"
#include "impl/GLSLProgram.h"
#include "physics/PhysicsBody.h"
#include "physics/PhysicsJoint.h"
#include "physics/PhysicsWorld.h"
#include "resources/WorldLoaderHpm.h"

#include <vector>
#include <set>
#include <limits>
#include <cmath>

#if defined(__linux__)
#include <unistd.h>
#endif
#include <sys/stat.h>
#include <fstream>
#include "resources/Resources.h"

cSomaBase *gpSomaBase = NULL;
static tString gsLoadReport;

static bool CachedTranspileHpslToGlsl(const tString &asHpsl, eGpuShaderType aType, tString &asGlsl, tString &asError)
{
	auto Fnv = [](const void *apData, size_t alSize, uint64_t alHash) {
		for (size_t i = 0; i < alSize; ++i)
			alHash = (alHash ^ ((const unsigned char *)apData)[i]) * 1099511628211ull;
		return alHash;
	};
	// output is only valid for the transpiler in this exact binary
	static const std::string sStamp = [&] {
		struct stat st = {};
		stat("/proc/self/exe", &st);
		return std::to_string(Fnv(&st.st_size, sizeof(st.st_size), Fnv(&st.st_mtim, sizeof(st.st_mtim), 14695981039346656037ull))) + "\n";
	}();
	char vName[17];
	snprintf(vName, sizeof(vName), "%016llx", (unsigned long long)Fnv(asHpsl.data(), asHpsl.size(), Fnv(&aType, sizeof(aType), 14695981039346656037ull)));
	std::string sFile = cString::To8Char(cResources::GetCacheFile(_W("hpsl/") + cString::To16Char(vName), _W("glsl")));
	std::ifstream in(sFile.c_str(), std::ios::binary);
	std::string sData((std::istreambuf_iterator<char>(in)), std::istreambuf_iterator<char>());
	if (sData.compare(0, sStamp.size(), sStamp) == 0)
	{
		asGlsl = sData.substr(sStamp.size());
		return true;
	}
	if (TranspileHpslToGlsl(asHpsl, aType, asGlsl, asError) == false)
		return false;
	std::string sTmp = sFile + "." + std::to_string(getpid());
	if (std::ofstream(sTmp.c_str(), std::ios::binary) << sStamp << asGlsl)
		rename(sTmp.c_str(), sFile.c_str());
	return true;
}

static void cSomaBase_HeadlessCmd_LuxEntity(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaLuxEntity *pEnt = cSomaLuxMap::GetCurrent() ? cSomaLuxMap::GetCurrent()->GetEntity(aReq.GetString("name", "")) : NULL;
	if (pEnt == NULL)
	{
		aResp.SetError("no such entity");
		return;
	}
	aResp.Set("name", pEnt->GetName());
	aResp.Set("type", pEnt->mpCore->meType);
	aResp.Set("class", pEnt->GetClassName());
	aResp.Set("script", pEnt->GetScript() ? tString(pEnt->GetScript()->GetObjectType()->GetName()) : tString(""));
	aResp.Set("file", pEnt->GetFileName());
	aResp.Set("health", pEnt->mpCore->mfHealth);
	aResp.Set("active", pEnt->mpCore->mbActive);
	aResp.Set("interaction_disabled", pEnt->mpCore->mbInteractionDisabled);
	aResp.Set("interact_callback", pEnt->GetInteractCallback());
	tString sCallbacks;
	for (auto &c : pEnt->mvCollideCallbacks)
		sCallbacks += c.msChild + ":" + c.msFunc + " ";
	aResp.Set("collide_callbacks", sCallbacks);
	cVector3f v = pEnt->GetPosition();
	aResp.Set("x", v.x);
	aResp.Set("y", v.y);
	aResp.Set("z", v.z);
	aResp.Set("agent", SomaAgentDebug(pEnt));
	aResp.Set("size", cString::ToString(pEnt->mpCore->mvSize.x) + " " + cString::ToString(pEnt->mpCore->mvSize.y) + " " + cString::ToString(pEnt->mpCore->mvSize.z));
	if (pEnt->mpImGui)
	{
		aResp.Set("gui_active", pEnt->mpCore->mbGuiActive);
		aResp.Set("gui_func", pEnt->GetOnGuiFunc());
		aResp.Set("gui_screen", pEnt->mpGuiSubMesh != NULL);
		aResp.Set("gui_calls", pEnt->mpCore->mlGuiCalls);
		aResp.Set("gui_draws", pEnt->mpCore->mlGuiDraws);
		aResp.Set("gui_cache_at", pEnt->mpCore->mfGuiCacheAtScreenSize);
		if (pEnt->mpGuiSubMesh)
			aResp.Set("gui_bv", pEnt->mpGuiSubMesh->GetBoundingVolume()->GetMin().ToString() + " " + pEnt->mpGuiSubMesh->GetBoundingVolume()->GetMax().ToString());
		aResp.Set("gui_ops", pEnt->mpImGui->DebugOps(12));
		cGuiSet *pSet = pEnt->mpImGui->GetSet();
		aResp.Set("gui_mtx", pSet->Get3DTransform().ToString());
		aResp.Set("gui_size", pSet->Get3DSize().ToString());
		aResp.Set("gui_virtual", pSet->GetVirtualSize().ToString());
		if (pEnt->mpGuiSubMesh)
		{
			aResp.Set("gui_color_mul", pEnt->mpGuiSubMesh->GetColorMul().ToString());
			aResp.Set("gui_material", pEnt->mpGuiSubMesh->GetMaterial() ? pEnt->mpGuiSubMesh->GetMaterial()->GetName() : tString("-"));
		}
	}
}

extern std::string gsSomaExecOutput;

class cSomaJointFrameFilter : public iPhysicsBodyCallback
{
public:
	std::map<iPhysicsBody *, std::set<iPhysicsBody *>> mmapIgnored;
	bool OnAABBCollide(iPhysicsBody *apBody, iPhysicsBody *apCollideBody) override
	{
		auto it = mmapIgnored.find(apBody);
		return it == mmapIgnored.end() || apBody->GetJointNum() == 0 || it->second.count(apCollideBody) == 0;
	}
	void OnBodyCollide(iPhysicsBody *, iPhysicsBody *, cPhysicsContactData *) override {}
};

static void cSomaBase_HeadlessCmd_ImGuiStats(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaImGui *pHud = SomaHudImGui();
	aResp.Set("hud_ops", pHud->GetDrawnOpNum());
	aResp.Set("hud_virtual_w", pHud->GetSet()->GetVirtualSize().x);
	aResp.Set("hud_virtual_h", pHud->GetSet()->GetVirtualSize().y);
	cSomaImGui *pFocus = cSomaImGui::GetInputFocus();
	aResp.Set("focus", pFocus ? pFocus->GetName() : tString(""));
	if (pFocus)
	{
		cVector2f vMouse = pFocus->GetMousePosition();
		aResp.Set("mouse_x", vMouse.x);
		aResp.Set("mouse_y", vMouse.y);
		aResp.Set("virtual_w", pFocus->GetSet()->GetVirtualSize().x);
		aResp.Set("virtual_h", pFocus->GetSet()->GetVirtualSize().y);
	}
}

static cSomaImGui *HeadlessImGui(const cHeadlessRequest &aReq)
{
	tString sName = aReq.GetString("name", "");
	if (sName.empty())
		return cSomaImGui::GetInputFocus();
	if (sName == "hud")
		return SomaHudImGui();
	cSomaLuxMap *pMap = cSomaLuxMap::GetCurrent();
	cSomaLuxEntity *pEnt = pMap ? pMap->GetEntity(sName) : NULL;
	return pEnt ? pEnt->mpImGui : NULL;
}

static void cSomaBase_HeadlessCmd_ImGuiOps(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaImGui *pGui = HeadlessImGui(aReq);
	if (pGui == NULL)
	{
		aResp.SetError("no imgui");
		return;
	}
	aResp.Set("ops", pGui->DebugOps(aReq.GetInt("n", 400)));
}

static void cSomaBase_HeadlessCmd_ImGuiCursor(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaImGui *pGui = HeadlessImGui(aReq);
	if (pGui == NULL)
	{
		aResp.SetError("no imgui");
		return;
	}
	cVector2f vPos(aReq.GetFloat("x", 0), aReq.GetFloat("y", 0));
	if (pGui->GetSet()->Is3D() == false)
	{
		// 2D sets follow the real mouse every frame: the caller moves it there
		cVector2f vScreen = gpSomaBase->mpEngine->GetGraphics()->GetLowLevel()->GetScreenSizeFloat();
		cVector2f vVirtual = pGui->GetSet()->GetVirtualSize();
		cVector2f v = vPos + pGui->GetSet()->GetVirtualSizeOffset();
		aResp.Set("screen_x", (int)(v.x * vScreen.x / vVirtual.x));
		aResp.Set("screen_y", (int)(v.y * vScreen.y / vVirtual.y));
		return;
	}
	cVector2f vRel = vPos - pGui->GetCursor3D();
	pGui->SetCursor3D(vPos);
	pGui->SendMouseVirtualPosition(vPos, vRel);
}

static void cSomaBase_HeadlessCmd_SoundStats(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	std::map<tString, int> mapCount;
	cSoundHandler *pSoundHandler = gpSomaBase->mpEngine->GetSound()->GetSoundHandler();
	std::vector<cSoundEntry *> vEntries;
	for (size_t i = 0; i < pSoundHandler->GetEntryNum(); ++i)
		vEntries.push_back(pSoundHandler->GetEntryAt(i));
	for (cSoundEntry *pEntry : vEntries)
		mapCount[pEntry->GetName() + (ohpl_sndch_read(pEntry->GetChannel(), OhplSndCh_Looping) != 0 ? " (loop)" : "")]++;
	tString sEntries;
	for (auto &it : mapCount)
		sEntries += cString::ToString(it.second) + " " + it.first + "\n";
	cVector3f vListener = gpSomaBase->mpEngine->GetSound()->GetLowLevel()->GetListenerPosition();
	tString sDetail;
	for (cSoundEntry *pEntry : vEntries)
	{
		void *pCh = pEntry->GetChannel();
		auto Rd = [pCh](int alWhat){ return (float)ohpl_sndch_read(pCh, alWhat); };
		auto Vec = [&Rd](int alFirst){ return cVector3f(Rd(alFirst), Rd(alFirst + 1), Rd(alFirst + 2)); };
		iSoundData *pData = static_cast<iSoundData*>(ohpl_sndch_data(pCh));
		float fDist = Rd(OhplSndCh_Is3D) != 0 ? cMath::Vector3Dist(Rd(OhplSndCh_Relative) != 0 ? vListener + Vec(OhplSndCh_RelPos) : Vec(OhplSndCh_Pos), vListener) : 0;
		sDetail += pEntry->GetName() + "|" + (pData ? pData->GetName() : "") + "|" + cString::ToString(pEntry->GetType()) + "|" +
				   cString::ToString(Rd(OhplSndCh_Volume)) + "|" + cString::ToString(pEntry->GetVolumeMul()) + "|" + (Rd(OhplSndCh_Looping) != 0 ? "1" : "0") + "|" +
				   (Rd(OhplSndCh_Is3D) != 0 ? "1" : "0") + "|" + cString::ToString(fDist) + "|" + cString::ToString(Rd(OhplSndCh_MinDist)) + "|" +
				   cString::ToString(Rd(OhplSndCh_MaxDist)) + "|" + cString::ToString(Rd(OhplSndCh_Elapsed)) + "|" +
				   cString::ToString(Rd(OhplSndCh_Total)) + "|" + (Rd(OhplSndCh_Paused) != 0 ? "1" : "0") + "\n";
	}
	aResp.Set("count", (int)vEntries.size());
	aResp.Set("entries", sEntries);
	aResp.Set("detail", sDetail);
	tString sRecent;
	for (size_t i = 0; i < pSoundHandler->GetRecentStartNum(); ++i)
		sRecent += pSoundHandler->GetRecentStart(i) + "\n";
	aResp.Set("recent", sRecent);
	if (cWorld *pWorld = gpSomaBase->GetCurrentWorld())
	{
		std::map<tString, int> mapEnt;
		cSoundEntityIterator it = pWorld->GetSoundEntityIterator();
		while (it.HasNext())
		{
			cSoundEntity *p = it.Next();
			mapEnt[p->GetName() + (p->IsStopped() ? " stopped" : " live") + (p->GetRemoveWhenOver() ? " rm" : " keep")]++;
		}
		tString sEnt;
		for (auto &e : mapEnt)
			sEnt += cString::ToString(e.second) + " " + e.first + "\n";
		aResp.Set("entities", sEnt);
	}
	aResp.Set("now", (int)cPlatform::GetApplicationTime());
	aResp.Set("listener", vListener.ToString());
	aResp.Set("soundscape", cSomaSoundscape::Get()->Describe());
	tString sEvents;
	for (cSomaSoundInstance *pInst : cSomaSoundEvents::Get()->GetInstances())
		sEvents += pInst->Describe() + "\n";
	aResp.Set("events", sEvents);
	cMusicHandler *pMusic = gpSomaBase->mpEngine->GetSound()->GetMusicHandler();
	aResp.Set("music", pMusic->GetCurrentSongName());
	aResp.Set("music_volume", pMusic->GetCurrentSongVolume());
	if (cMusicEntry *pSong = pMusic->GetCurrentSong())
		aResp.Set("music_stream", cString::ToString((float)ohpl_sndch_read(pSong->mpStream, OhplSndCh_Volume)) + " " + cString::ToString((float)ohpl_sndch_read(pSong->mpStream, OhplSndCh_Elapsed)) + "/" +
									  cString::ToString((float)ohpl_sndch_read(pSong->mpStream, OhplSndCh_Total)) + (ohpl_sndch_read(pSong->mpStream, OhplSndCh_Playing) != 0 ? "" : " stopped") +
									  (ohpl_sndch_read(pSong->mpStream, OhplSndCh_Paused) != 0 ? " paused" : ""));
}

static void cSomaBase_HeadlessCmd_BodyContacts(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaLuxMap *pMap = cSomaLuxMap::GetCurrent();
	cSomaLuxEntity *pEnt = pMap ? pMap->GetEntity(aReq.GetString("name", "")) : NULL;
	if (pEnt == NULL)
	{
		aResp.SetError("no such entity");
		return;
	}
	iPhysicsWorld *pWorld = pMap->GetWorld()->GetPhysicsWorld();
	std::vector<iPhysicsBody *> vBodies = pEnt->mvBodies;
	iCharacterBody *pChar = pEnt->mpCore->meType == eSomaLuxEntityType_Player && cSomaLuxPlayer::Get() ? cSomaLuxPlayer::Get()->GetCharacterBody() : SomaAgentGetBody(pEnt);
	if (pChar)
		vBodies = {pChar->GetCurrentBody()};
	tString sOut;
	for (iPhysicsBody *pBody : vBodies)
	{
		cMatrixf mtx = pBody->GetLocalMatrix();
		if (pChar && aReq.HasKey("x"))
			mtx.SetTranslation(cVector3f(aReq.GetFloat("x", 0), aReq.GetFloat("y", 0) + pChar->GetSize().y / 2, aReq.GetFloat("z", 0)));
		cBoundingVolume bv = *pBody->GetBoundingVolume();
		bv.SetPosition(mtx.GetTranslation());
		cPhysicsBodyIterator it = pWorld->GetBodyIterator();
		while (it.HasNext())
		{
			iPhysicsBody *pOther = it.Next();
			if (pOther == pBody || (pChar ? pOther->GetCollideCharacter() : pOther->GetCollide()) == false || cMath::CheckBVIntersection(bv, *pOther->GetBoundingVolume()) == false)
				continue;
			cCollideData data;
			data.SetMaxSize(32);
			if (pWorld->CheckShapeCollision(pBody->GetShape(), mtx, pOther->GetShape(), pOther->GetLocalMatrix(), data, 32, true))
			{
				sOut += pBody->GetName() + " x " + pOther->GetName() + (pOther->IsActive() ? "" : " (inactive)") + "\n";
				for (int i = 0; i < data.mlNumOfPoints; ++i)
					sOut += "  depth " + cString::ToString(data.mvContactPoints[i].mfDepth) + " n " + data.mvContactPoints[i].mvNormal.ToString() +
							" at " + data.mvContactPoints[i].mvPoint.ToString() + "\n";
			}
		}
	}
	aResp.Set("contacts", sOut);
}

static tString GridNavPath(const cVector3f &vStart, const cVector3f &avGoal, int alMaxExpand)
{
	cSomaLuxMap *pMap = cSomaLuxMap::GetCurrent();
	if (pMap == NULL)
		return "";
	struct cProbe : iPhysicsRayCallback
	{
		iPhysicsWorld *mpPhys;
		iPhysicsBody *mpSkip = NULL;
		tFlag mlFlags;
		iCollideShape *mpSlab, *mpStand, *mpCrouch;
		float mfDist;
		bool OnIntersect(iPhysicsBody *b, cPhysicsRayParams *p) override
		{
			if (b->IsCharacter() == false && b->GetCollideCharacter() && iPhysicsBody::CollideFlagsMatch(mlFlags, b->GetCollideFlags()) && p->mfDist < mfDist)
				mfDist = p->mfDist;
			return true;
		}
		bool Hit(iCollideShape *apShape, const float *v) { return mpPhys->CheckShapeWorldCollision(NULL, apShape, cMath::MatrixTranslate(cVector3f(v[0], v[1], v[2])), mpSkip, false, true, NULL, false, 0, mlFlags); }
	} probe;
	probe.mpPhys = pMap->GetWorld()->GetPhysicsWorld();
	probe.mlFlags = SomaCollideFlag("+player");
	if (cSomaLuxPlayer::Get() && cSomaLuxPlayer::Get()->GetCharacterBody())
		probe.mpSkip = cSomaLuxPlayer::Get()->GetCharacterBody()->GetCurrentBody();
	probe.mpSlab = probe.mpPhys->CreateBoxShape(cVector3f(0.3f, 0.06f, 0.3f), NULL);
	probe.mpStand = probe.mpPhys->CreateBoxShape(cVector3f(0.5f, 1.55f, 0.5f), NULL);
	probe.mpCrouch = probe.mpPhys->CreateBoxShape(cVector3f(0.5f, 0.7f, 0.5f), NULL);
	OhplSoGridHost host = {&probe,
		+[](void *c, const float *f, const float *t) {
			cProbe &p = *(cProbe *)c;
			p.mfDist = 1e9f;
			p.mpPhys->CastRay(&p, cVector3f(f[0], f[1], f[2]), cVector3f(t[0], t[1], t[2]), true, false, false);
			return p.mfDist;
		},
		+[](void *c, const float *v) { cProbe &p = *(cProbe *)c; return p.Hit(p.mpSlab, v); },
		+[](void *c, bool abCrouch, const float *v) {
			cProbe &p = *(cProbe *)c;
			float fMid = abCrouch ? 0.8f : 1.225f;
			float w[3] = {v[0], v[1] + fMid, v[2]};
			return p.Hit(abCrouch ? p.mpCrouch : p.mpStand, w) == false;
		}};
	tString sOut;
	ohpl_so_grid_nav_path(&host, &vStart.x, &avGoal.x, alMaxExpand, &sOut, +[](void *c, const unsigned char *p, size_t n) { ((tString *)c)->assign((const char *)p, n); });
	probe.mpPhys->DestroyShape(probe.mpStand);
	probe.mpPhys->DestroyShape(probe.mpCrouch);
	probe.mpPhys->DestroyShape(probe.mpSlab);
	return sOut;
}

static std::string ScriptValueString(asIScriptEngine *apEngine, int alTypeId, void *apAddr)
{
	char sBuf[64];
	switch (alTypeId)
	{
	case asTYPEID_BOOL: return *(bool *)apAddr ? "true" : "false";
	case asTYPEID_INT8: return std::to_string(*(int8_t *)apAddr);
	case asTYPEID_INT16: return std::to_string(*(int16_t *)apAddr);
	case asTYPEID_INT32: return std::to_string(*(int32_t *)apAddr);
	case asTYPEID_INT64: return std::to_string(*(int64_t *)apAddr);
	case asTYPEID_UINT8: return std::to_string(*(uint8_t *)apAddr);
	case asTYPEID_UINT16: return std::to_string(*(uint16_t *)apAddr);
	case asTYPEID_UINT32: return std::to_string(*(uint32_t *)apAddr);
	case asTYPEID_UINT64: return std::to_string(*(uint64_t *)apAddr);
	case asTYPEID_FLOAT: snprintf(sBuf, sizeof(sBuf), "%g", *(float *)apAddr); return sBuf;
	case asTYPEID_DOUBLE: snprintf(sBuf, sizeof(sBuf), "%g", *(double *)apAddr); return sBuf;
	}
	asITypeInfo *pType = apEngine->GetTypeInfoById(alTypeId);
	if (pType == NULL)
		return "?";
	tString sName = pType->GetName();
	if (pType->GetFlags() & asOBJ_ENUM)
		return std::to_string(*(int *)apAddr);
	if (alTypeId & asTYPEID_OBJHANDLE)
		return *(void **)apAddr ? sName + "@" : "null";
	if (sName == "tString")
		return "\"" + *(tString *)apAddr + "\"";
	if (sName == "cVector3f")
	{
		cVector3f v = *(cVector3f *)apAddr;
		snprintf(sBuf, sizeof(sBuf), "(%g %g %g)", v.x, v.y, v.z);
		return sBuf;
	}
	if (sName == "cVector2f")
	{
		cVector2f v = *(cVector2f *)apAddr;
		snprintf(sBuf, sizeof(sBuf), "(%g %g)", v.x, v.y);
		return sBuf;
	}
	if (sName == "array")
		return "array[" + std::to_string(((OhplEasArray *)apAddr)->GetSize()) + "]";
	return sName;
}

static void cSomaBase_HeadlessCmd_ScriptVars(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	tString sName = aReq.GetString("name", ""), sPath;
	size_t lDot = sName.find('.');
	if (lDot != tString::npos)
	{
		sPath = sName.substr(lDot + 1);
		sName = sName.substr(0, lDot);
	}
	std::string sOut;
	std::vector<std::pair<tString, asIScriptObject *>> vObjs;
	if (cSomaLuxMap::GetCurrent())
		vObjs.emplace_back("Map", cSomaLuxMap::GetCurrent()->GetScript());
	for (cSomaLuxScriptable *p : cSomaLuxScriptable::GetAll())
		vObjs.emplace_back(p->msScriptName, p->GetScript());
	for (auto &[sObjName, pObj] : vObjs)
	{
		if (pObj == NULL)
			continue;
		tString sClass = pObj->GetObjectType()->GetName();
		if (sName.empty())
		{
			sOut += sObjName + " " + sClass + "\n";
			continue;
		}
		if (sObjName != sName && sClass != sName)
			continue;
		for (tString sRest = sPath; pObj && !sRest.empty();)
		{
			size_t l = sRest.find('.');
			tString sProp = sRest.substr(0, l);
			sRest = l == tString::npos ? "" : sRest.substr(l + 1);
			asIScriptObject *pNext = NULL;
			for (asUINT i = 0; i < pObj->GetPropertyCount(); ++i)
				if (sProp == pObj->GetPropertyName(i) && (pObj->GetPropertyTypeId(i) & asTYPEID_SCRIPTOBJECT))
				{
					void *pAddr = pObj->GetAddressOfProperty(i);
					pNext = (asIScriptObject *)((pObj->GetPropertyTypeId(i) & asTYPEID_OBJHANDLE) ? *(void **)pAddr : pAddr);
				}
			pObj = pNext;
		}
		if (pObj == NULL)
			continue;
		if (aReq.HasKey("set"))
		{
			tString sVar = aReq.GetString("var", "");
			for (asUINT i = 0; i < pObj->GetPropertyCount(); ++i)
			{
				if (sVar != pObj->GetPropertyName(i))
					continue;
				void *pAddr = pObj->GetAddressOfProperty(i);
				int lType = pObj->GetPropertyTypeId(i);
				tString sVal = aReq.GetString("set", "");
				if (lType == asTYPEID_BOOL)
					*(bool *)pAddr = sVal == "1" || sVal == "true";
				else if (lType == asTYPEID_INT32)
					*(int *)pAddr = atoi(sVal.c_str());
				else if (lType == asTYPEID_FLOAT)
					*(float *)pAddr = (float)atof(sVal.c_str());
			}
		}
		sClass = pObj->GetObjectType()->GetName();
		sOut += "[" + sObjName + " " + sClass + "]\n";
		for (asUINT i = 0; i < pObj->GetPropertyCount(); ++i)
			sOut += tString(pObj->GetPropertyName(i)) + "=" +
					ScriptValueString(pObj->GetEngine(), pObj->GetPropertyTypeId(i), pObj->GetAddressOfProperty(i)) + "\n";
	}
	aResp.Set("output", sOut);
}

static void cSomaBase_HeadlessCmd_Translucents(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaBase *pBase = (cSomaBase*)apUserData;
	cRendererDeferred *pDeferred = static_cast<cRendererDeferred*>(pBase->mpEngine->GetGraphics()->GetRenderer(eRenderer_Main));
	if(pDeferred == NULL || pDeferred->GetCurrentRenderList() == NULL) { aResp.SetError("no render list"); return; }
	cRendererDeferred::mlDebugSkipTranslucent = aReq.GetInt("skip", -1);
	tString sOut = "[";
	cRenderableVecIterator it = pDeferred->GetCurrentRenderList()->GetArrayIterator(eRenderListType_Translucent);
	for(int i=0; it.HasNext(); ++i)
	{
		iRenderable *pObj = it.Next();
		cMaterial *pMat = pObj->GetMaterial();
		if(i>0) sOut += ",";
		iTexture *pDiffuse = pMat ? pMat->GetTexture(eMaterialTexture_Diffuse) : NULL;
		sOut += "\"" + cString::ToString(i) + " " + pObj->GetName() + " " + (pMat ? pMat->GetName() : tString("-")) +
				" diffuse=" + (pDiffuse ? pDiffuse->GetName() + ":" + cString::ToString((int)pDiffuse->GetPixelFormat()) : tString("none")) + "\"";
	}
	aResp.SetRaw("objects", sOut + "]");
}

static void cSomaBase_HeadlessCmd_Uniforms(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaBase *pBase = (cSomaBase*)apUserData;
	cRendererDeferred *pDeferred = static_cast<cRendererDeferred*>(pBase->mpEngine->GetGraphics()->GetRenderer(eRenderer_Main));
	if(pDeferred == NULL || pDeferred->GetCurrentRenderList() == NULL) { aResp.SetError("no render list"); return; }
	int lIdx = aReq.GetInt("translucent", 0);
	cRenderableVecIterator it = pDeferred->GetCurrentRenderList()->GetArrayIterator(eRenderListType_Translucent);
	for(int i=0; it.HasNext(); ++i)
	{
		iRenderable *pObj = it.Next();
		if(i != lIdx) continue;
		cMaterial *pMat = pObj->GetMaterial();
		iGpuProgram *pProg = pMat ? pMat->GetProgram(0, (eMaterialRenderMode)aReq.GetInt("mode", eMaterialRenderMode_Diffuse)) : NULL;
		if(pProg == NULL) { aResp.SetError("no program"); return; }
		aResp.Set("program", pProg->GetName());
		aResp.Set("uniforms", pProg->DumpUniforms());
		tString sUnits;
		for(int j=0; j<kMaxTextureUnits; ++j)
		{
			iTexture *pTex = pMat->GetTextureInUnit((eMaterialRenderMode)aReq.GetInt("mode", eMaterialRenderMode_Diffuse), j);
			if(pTex) sUnits += cString::ToString(j) + " " + cString::ToString((int)(intptr_t)pTex) + " " + pTex->GetName() + "\n";
		}
		sUnits += "refl " + cString::ToString((int)(intptr_t)pDeferred->GetReflectionTexture()) + " refr " + cString::ToString((int)(intptr_t)pDeferred->GetRefractionTexture());
		aResp.Set("units", sUnits);
		return;
	}
	aResp.SetError("no such translucent");
}

static void cSomaBase_HeadlessCmd_PickEntity(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaBase *pBase = (cSomaBase*)apUserData;
	cWorld *pWorld = pBase->GetCurrentWorld();
	cCamera *pCam = pBase->GetDebugCamera();
	if(pWorld == NULL || pCam == NULL) { aResp.SetError("no world loaded"); return; }
	cVector3f vStart, vDir;
	float fMaxT = 1e30f;
	if(aReq.HasKey("x2"))
	{
		vStart = cVector3f(aReq.GetFloat("x", 0), aReq.GetFloat("y", 0), aReq.GetFloat("z", 0));
		vDir = cVector3f(aReq.GetFloat("x2", 0), aReq.GetFloat("y2", 0), aReq.GetFloat("z2", 0)) - vStart;
		fMaxT = vDir.Length();
		vDir.Normalize();
	}
	else
		pCam->UnProject(&vStart, &vDir, cVector2f(aReq.GetFloat("x", 0.5f), aReq.GetFloat("y", 0.5f)), 1);
	std::vector<std::pair<float, tString>> vHits;
	auto uvString = [](iVertexBuffer *pVtx, const unsigned int *pTri, float u, float w) -> tString {
		const float *pUV = pVtx->GetFloatArray(eVertexBufferElement_Texture0);
		if(pUV == NULL) return "";
		int n = pVtx->GetElementNum(eVertexBufferElement_Texture0);
		float fU = 0, fV = 0, fW[3] = {1 - u - w, u, w};
		for(int k = 0; k < 3; ++k) { fU += fW[k]*pUV[pTri[k]*n]; fV += fW[k]*pUV[pTri[k]*n+1]; }
		return " uv=" + cString::ToString(fU) + "," + cString::ToString(fV);
	};
	auto test = [&](cMeshEntity *pEnt) {
		if(pEnt->IsVisible() == false) return;
		for(int i = 0; i < pEnt->GetSubMeshEntityNum(); ++i)
		{
			cSubMeshEntity *pSub = pEnt->GetSubMeshEntity(i);
			if(pSub->IsVisible() == false) continue;
			iVertexBuffer *pVtx = pSub->GetVertexBuffer();
			cMatrixf *pModel = pSub->GetModelMatrix(NULL);
			cMatrixf mtxInv = pModel ? cMath::MatrixInverse(*pModel) : cMatrixf::Identity;
			cVector3f vS = cMath::MatrixMul(mtxInv, vStart), vD = cMath::MatrixMul3x3(mtxInv, vDir);
			const float *pPos = pVtx->GetFloatArray(eVertexBufferElement_Position);
			int lStride = pVtx->GetElementNum(eVertexBufferElement_Position);
			const unsigned int *pIdx = pVtx->GetIndices();
			float fBest = 1e30f, fBu = 0, fBw = 0;
			int lBestTri = -1;
			for(int t = 0; t + 2 < pVtx->GetIndexNum(); t += 3)
			{
				cVector3f v[3];
				for(int k = 0; k < 3; ++k) v[k] = cVector3f(pPos[pIdx[t+k]*lStride], pPos[pIdx[t+k]*lStride+1], pPos[pIdx[t+k]*lStride+2]);
				cVector3f e1 = v[1]-v[0], e2 = v[2]-v[0], p = cMath::Vector3Cross(vD, e2);
				float det = cMath::Vector3Dot(e1, p);
				if(std::fabs(det) < 1e-12f) continue;
				cVector3f tv = vS - v[0];
				float u = cMath::Vector3Dot(tv, p)/det;
				if(u < 0 || u > 1) continue;
				cVector3f q = cMath::Vector3Cross(tv, e1);
				float w = cMath::Vector3Dot(vD, q)/det;
				if(w < 0 || u + w > 1) continue;
				float fT = cMath::Vector3Dot(e2, q)/det;
				if(fT > 0 && fT < fBest) { fBest = fT; fBu = u; fBw = w; lBestTri = t; }
			}
			if(fBest < 1e30f)
			{
				cVector3f vHit = pModel ? cMath::MatrixMul(*pModel, vS + vD*fBest) : vS + vD*fBest;
				float fDist = cMath::Vector3Dist(vStart, vHit);
				if(fDist < fMaxT)
					vHits.push_back(std::make_pair(fDist, pEnt->GetName() + "/" + pSub->GetName() + (pSub->GetMaterial() ? " " + pSub->GetMaterial()->GetName() : "") +
						(pSub->GetRenderFlagBit(eRenderableFlag_ShadowCaster) ? "" : " noshadow") + uvString(pVtx, pIdx + lBestTri, fBu, fBw)));
			}
		}
	};
	cMeshEntityIterator it = pWorld->GetDynamicMeshEntityIterator();
	while(it.HasNext()) test(it.Next());
	it = pWorld->GetStaticMeshEntityIterator();
	while(it.HasNext()) test(it.Next());
	std::sort(vHits.begin(), vHits.end());
	tString sOut = "";
	for(size_t i = 0; i < vHits.size() && i < 8; ++i)
		sOut += cString::ToString(vHits[i].first) + " " + vHits[i].second + "\n";
	aResp.Set("hits", sOut);
}

static void cSomaBase_HeadlessCmd_SetEntity(void *apUserData, const cHeadlessRequest &aReq, cHeadlessResponse &aResp)
{
	cSomaBase *pBase = (cSomaBase*)apUserData;
	if(pBase->GetCurrentWorld() == NULL) { aResp.SetError("no world loaded"); return; }
	tString sPattern = aReq.GetString("name", "");
	bool bVisible = aReq.GetBool("visible", true);
	int lCount = 0;
	for(int lPass=0; lPass<2; ++lPass)
	{
		cMeshEntityIterator it = lPass==0 ? pBase->GetCurrentWorld()->GetStaticMeshEntityIterator() : pBase->GetCurrentWorld()->GetDynamicMeshEntityIterator();
		while(it.HasNext())
		{
			cMeshEntity *pEnt = it.Next();
			if(fnmatch(sPattern.c_str(), pEnt->GetName().c_str(), 0) != 0) continue;
			pEnt->SetVisible(bVisible);
			++lCount;
		}
	}
	aResp.Set("count", lCount);
}

static void HcEmit(OhplSoHcSink apSink, void *apCtx, const tString &asText)
{
	apSink(apCtx, (const unsigned char *)asText.data(), asText.size());
}

static bool HcCamera(void *, float *apOut)
{
	cCamera *pCam = gpSomaBase->GetDebugCamera();
	if (pCam == NULL)
		return false;
	apOut[0] = pCam->GetPosition().x;
	apOut[1] = pCam->GetPosition().y;
	apOut[2] = pCam->GetPosition().z;
	apOut[3] = pCam->GetPitch();
	apOut[4] = pCam->GetYaw();
	apOut[5] = pCam->GetFOV();
	return true;
}

static void HcCameraSet(void *, const float *apPos, const float *apPitch, const float *apYaw)
{
	cCamera *pCam = gpSomaBase->GetDebugCamera();
	if (apPos)
		pCam->SetPosition(cVector3f(apPos[0], apPos[1], apPos[2]));
	if (apPitch)
		pCam->SetPitch(*apPitch);
	if (apYaw)
		pCam->SetYaw(*apYaw);
}

static bool HcPlayer(void *, OhplSoPlayer *apOut)
{
	cSomaLuxPlayer *pPlayer = cSomaLuxPlayer::Get();
	if (pPlayer == NULL)
		return false;
	static const tString sNone;
	const tString &sState = pPlayer->GetState() ? pPlayer->GetState()->msName : sNone;
	const tString &sMove = pPlayer->GetMoveState() ? pPlayer->GetMoveState()->msName : sNone;
	apOut->active = pPlayer->IsActive();
	apOut->state = (const unsigned char *)sState.data();
	apOut->state_len = sState.size();
	apOut->move_state = (const unsigned char *)sMove.data();
	apOut->move_len = sMove.size();
	apOut->health = pPlayer->Health();
	iCharacterBody *pBody = pPlayer->GetCharacterBody();
	apOut->has_body = pBody != NULL;
	if (pBody)
	{
		cVector3f v = pBody->GetFeetPosition();
		apOut->feet[0] = v.x;
		apOut->feet[1] = v.y;
		apOut->feet[2] = v.z;
		apOut->yaw = pBody->GetYaw();
		apOut->on_ground = pBody->IsOnGround();
		apOut->max_fwd = pBody->GetMaxPositiveMoveSpeed(eCharDir_Forward);
	}
	return true;
}

static int HcTexture(void *, const OhplSoTexQuery *apQ, OhplSoTex *apOut)
{
	static std::vector<float> vPixels;
	cRendererDeferred *pDeferred = static_cast<cRendererDeferred *>(gpSomaBase->mpEngine->GetGraphics()->GetRenderer(eRenderer_Main));
	iTexture *pTex = pDeferred ? pDeferred->GetDebugGBufferTexture(apQ->target) : NULL;
	if (apQ->has_light && pDeferred)
	{
		cWorld *pWorld = gpSomaBase->GetCurrentWorld();
		iLight *pLight = pWorld ? pWorld->GetLight(tString((const char *)apQ->light, apQ->light_len)) : NULL;
		pTex = pLight ? pDeferred->GetDebugShadowTexture(pLight) : NULL;
	}
	if (apQ->has_screen)
	{
		cSomaLuxEntity *pEnt = cSomaLuxMap::GetCurrent() ? cSomaLuxMap::GetCurrent()->GetEntity(tString((const char *)apQ->screen, apQ->screen_len)) : NULL;
		cMaterial *pMat = pEnt && pEnt->mpGuiSubMesh ? pEnt->mpGuiSubMesh->GetCustomMaterial() : NULL;
		pTex = pMat ? pMat->GetTexture(eMaterialTexture_Diffuse) : NULL;
	}
	if (apQ->has_camera)
		pTex = SomaGetCameraTexture(tString((const char *)apQ->camera, apQ->camera_len));
	if (pTex == NULL)
		return pDeferred ? 2 : 1;
	if (pTex->GetRawPixelsRGBAFloat(vPixels) == false)
		return 3;
	apOut->width = pTex->GetWidth();
	apOut->height = pTex->GetHeight();
	apOut->pixels = vPixels.data();
	return 0;
}

static int HcJson(void *, int alKind, const unsigned char *apName, size_t alLen, int alN, OhplSoHcSink apSink, void *apCtx)
{
	cWorld *pWorld = gpSomaBase->GetCurrentWorld();
	cViewport *pViewport = gpSomaBase->GetCurrentViewport();
	iRenderer *pRenderer = gpSomaBase->mpEngine->GetGraphics()->GetRenderer(eRenderer_Main);
	switch (alKind)
	{
	case 0:
		if (pWorld == NULL)
			return 1;
		HcEmit(apSink, apCtx, cEngineDiagnostics::GetWorldStatsJson(pWorld));
		return 0;
	case 1:
		if (pViewport == NULL)
			return 2;
		if (alN >= 0)
			cEngineDiagnostics::mbGpuTiming = alN != 0;
		HcEmit(apSink, apCtx, cEngineDiagnostics::GetRenderStatsJson(pViewport, gpSomaBase->mpEngine->GetGraphics()));
		return 0;
	case 2:
	{
		if (pWorld == NULL)
			return 1;
		tString sInfo = cEngineDiagnostics::GetEntityInfoJson(pWorld, tString((const char *)apName, alLen));
		if (sInfo == "")
			return 3;
		HcEmit(apSink, apCtx, sInfo);
		return 0;
	}
	default:
		if (pWorld == NULL || gpSomaBase->GetDebugCamera() == NULL)
			return 1;
		HcEmit(apSink, apCtx, cEngineDiagnostics::GetLightsJson(pWorld, gpSomaBase->GetDebugCamera()->GetPosition(), alN, pRenderer ? pRenderer->GetCurrentRenderList() : NULL));
		return 0;
	}
}

static int HcSetLight(void *, const unsigned char *apName, size_t alLen, bool abVisible, int alShadows)
{
	if (gpSomaBase->GetCurrentWorld() == NULL)
		return 1;
	iLight *pLight = gpSomaBase->GetCurrentWorld()->GetLight(tString((const char *)apName, alLen));
	if (pLight == NULL)
		return 2;
	pLight->SetVisible(abVisible);
	if (alShadows >= 0)
		pLight->SetCastShadows(alShadows != 0);
	return 0;
}

static int HcRenderSetting(void *, int alId, bool abValue, float afValue)
{
	if (gpSomaBase->GetCurrentViewport() == NULL)
		return 1;
	cRenderSettings *pSettings = gpSomaBase->GetCurrentViewport()->GetRenderSettings();
	cWorld *pWorld = gpSomaBase->GetCurrentWorld();
	switch (alId)
	{
	case 0: pSettings->mbUseOcclusionCulling = abValue; break;
	case 1: pSettings->mbUseDelayedOcclusionCulling = abValue; break;
	case 2: pSettings->mbSSAOActive = abValue; break;
	case 3: pSettings->mbRenderShadows = abValue; break;
	case 4: pSettings->mbUseEdgeSmooth = abValue; break;
	case 5: pSettings->mbUseFxaa = abValue; break;
	case 6: cRendererDeferred::SetDepthCullLights(abValue); break;
	case 7: pSettings->mbLog = abValue; break;
	case 8: iRenderer::SetShadowCull(abValue); break;
	case 9: iRenderer::SetSunCasterCull(abValue); break;
	case 10: iRenderer::SetShadowDepthClamp(abValue); break;
	case 11: pSettings->mfShadowMapBias = afValue; break;
	case 12: pSettings->mfShadowMapSlopeScaleBias = afValue; break;
	case 13: case 14: case 15: case 16: case 17: case 18:
	{
		int lBit = 1 << (alId - 13);
		cRendererDeferred::mlDebugSkipPasses = abValue ? (cRendererDeferred::mlDebugSkipPasses & ~lBit) : (cRendererDeferred::mlDebugSkipPasses | lBit);
		break;
	}
	case 19:
		if (pWorld == NULL)
			return 2;
		pWorld->SetFogActive(abValue);
		break;
	case 20:
		if (pWorld == NULL)
			return 2;
		pWorld->SetDepthOfFieldActive(abValue);
		break;
	default: return 2;
	}
	return 0;
}

static bool HcRaycast(void *, const float *apFrom, const float *apTo, bool abPrefilter, bool abBodies, OhplSoHcHitCb apHit, OhplSoHcBodyCb apBody, void *apCtx)
{
	cSomaLuxMap *pMap = cSomaLuxMap::GetCurrent();
	if (pMap == NULL)
		return false;
	cVector3f vFrom(apFrom[0], apFrom[1], apFrom[2]), vTo(apTo[0], apTo[1], apTo[2]);
	std::map<iPhysicsBody *, tString> mapOwner;
	for (cSomaLuxEntity *pEnt : pMap->GetEntities())
		for (iPhysicsBody *pBody : pEnt->mvBodies)
			mapOwner[pBody] = pEnt->GetName();
	struct cHits : iPhysicsRayCallback
	{
		std::vector<std::pair<float, iPhysicsBody *>> mvHits;
		bool OnIntersect(iPhysicsBody *pBody, cPhysicsRayParams *apParams) override
		{
			mvHits.push_back(std::make_pair(apParams->mfDist, pBody));
			return true;
		}
	} hits;
	iPhysicsWorld *pPhys = pMap->GetWorld()->GetPhysicsWorld();
	pPhys->CastRay(&hits, vFrom, vTo, true, false, false, abPrefilter);
	std::sort(hits.mvHits.begin(), hits.mvHits.end());
	for (auto &h : hits.mvHits)
	{
		const tString &sName = h.second->GetName(), &sOwner = mapOwner[h.second];
		apHit(apCtx, h.first, (const unsigned char *)sName.data(), sName.size(), (const unsigned char *)sOwner.data(), sOwner.size(),
			  h.second->GetMass(), h.second->GetCollide(), h.second->GetCollideCharacter());
	}
	if (abBodies == false)
		return true;
	cVector3f vMin = cMath::Vector3Min(vFrom, vTo), vMax = cMath::Vector3Max(vFrom, vTo);
	cPhysicsBodyIterator it = pPhys->GetBodyIterator();
	while (it.HasNext())
	{
		iPhysicsBody *pBody = it.Next();
		cBoundingVolume *pBV = pBody->GetBoundingVolume();
		if (cMath::CheckAABBIntersection(vMin, vMax, pBV->GetMin(), pBV->GetMax()))
			apBody(apCtx, (const unsigned char *)pBody->GetName().data(), pBody->GetName().size(), pBody->IsActive(), pBody->GetCollide(), &pBV->GetMin().x, &pBV->GetMax().x);
	}
	return true;
}

static bool HcBodies(void *, OhplSoHcPhysCb apRow, void *apCtx)
{
	cSomaLuxMap *pMap = cSomaLuxMap::GetCurrent();
	if (pMap == NULL)
		return false;
	cPhysicsBodyIterator it = pMap->GetWorld()->GetPhysicsWorld()->GetBodyIterator();
	while (it.HasNext())
	{
		iPhysicsBody *pBody = it.Next();
		int lKind = pBody->IsCharacter() ? 0 : pBody->GetMass() == 0 ? 1 : pBody->GetEnabled() ? 3 : 2;
		float fSpeed = lKind == 3 ? pBody->GetLinearVelocity().Length() + pBody->GetAngularVelocity().Length() : 0;
		apRow(apCtx, (const unsigned char *)pBody->GetName().data(), pBody->GetName().size(), lKind, fSpeed);
	}
	return true;
}

static void HcStubs(void *, OhplSoHcStubCb apRow, void *apCtx)
{
	for (auto &it : cSomaScriptApi::GetStubCallCounts())
		apRow(apCtx, it.second, (const unsigned char *)it.first.data(), it.first.size());
}

static bool HcProfile(void *, bool abReset, OhplSoHcProfCb apRow, void *apCtx)
{
	cSomaScriptRuntime *pRt = cSomaScriptRuntime::Get();
	if (pRt == NULL)
		return false;
	if (abReset)
	{
		pRt->mmapProfile.clear();
		pRt->mbProfile = true;
	}
	for (auto &it : pRt->mmapProfile)
		apRow(apCtx, it.second.first, it.second.second, (const unsigned char *)it.first.data(), it.first.size());
	return true;
}

static int HcExec(void *, const unsigned char *apCode, size_t alCode, const unsigned char *apModule, size_t alModule, OhplSoHcSink apErr, void *apErrCtx, OhplSoHcSink apOut, void *apOutCtx)
{
	cSomaScriptRuntime *pRuntime = cSomaScriptRuntime::Get();
	if (pRuntime == NULL)
		return -1;
	std::string sError;
	gsSomaExecOutput.clear();
	bool bOk = pRuntime->Exec(std::string((const char *)apCode, alCode), std::string((const char *)apModule, alModule), sError);
	HcEmit(apErr, apErrCtx, sError);
	HcEmit(apOut, apOutCtx, gsSomaExecOutput);
	return bOk;
}

static void HcNav(void *, bool abGrid, const float *apFrom, const float *apTo, int alMax, OhplSoHcSink apSink, void *apCtx)
{
	cVector3f vFrom(apFrom[0], apFrom[1], apFrom[2]), vTo(apTo[0], apTo[1], apTo[2]);
	HcEmit(apSink, apCtx, abGrid ? GridNavPath(vFrom, vTo, alMax) : SomaNavPath(vFrom, vTo));
}

static bool HcLoadMap(void *, const unsigned char *apMap, size_t alMap, const float *apPos, const unsigned char *apPosName, size_t alPosName, OhplSoHcSink apErr, void *apErrCtx)
{
	tString sError;
	if (gpSomaBase->LoadMap(tString((const char *)apMap, alMap), cVector3f(apPos[0], apPos[1], apPos[2]), sError, tString((const char *)apPosName, alPosName)))
		return true;
	HcEmit(apErr, apErrCtx, sError);
	return false;
}

static void HcLoadReport(void *, OhplSoHcSink apSink, void *apCtx)
{
	HcEmit(apSink, apCtx, gsLoadReport);
}

static OhplSoHc gSomaHc = {NULL, HcCamera, HcCameraSet, [](void *) { return gpSomaBase->mpEngine->GetFPS(); }, HcPlayer, HcTexture, HcJson, HcSetLight,
						   HcRenderSetting, HcRaycast, HcBodies, HcStubs, HcProfile, HcExec, HcNav, HcLoadMap, HcLoadReport};

cSomaBase::cSomaBase()
{
	mpEngine = NULL;

	mpSplash = NULL;
	mpGammaScreen = NULL;

	mpTestWorld = NULL;
	mpDebugCamera = NULL;
	mpDebugViewport = NULL;
	mpDebugCameraController = NULL;
	mbUseRealPlayer = true;

	mpScriptRuntime = NULL;
	mpLuxMap = NULL;
	mpLuxUpdater = NULL;
	mpLuxGame = NULL;
}

void SomaReadUserScreenConfig(cSomaConfig *apCfg);
void SomaApplyTextureConfig();
void SomaApplyRenderConfig(cViewport *apViewport);
void SomaApplyWindowMode(const cSomaConfig *apCfg);

cSomaBase::~cSomaBase()
{
}

bool cSomaBase::Init(const tString &asCommandline)
{
	// log file first: early Log()/Error() must not land in the Steam install
	SetupLogFile();

	if (ParseCommandLine(asCommandline) == false)
		return false;

	if (InitMainConfig() == false)
		return false;

	// before InitEngine(): engine-init shader lookups cache NULL otherwise
	cGpuShaderManager::SetHpslTranspileCallback(CachedTranspileHpslToGlsl);

	// SOMA writes raw signed normals; unsigned 32-bit G-buffer clamps them. Before InitEngine()
	cRendererDeferred::SetGBufferType(eDeferredGBuffer_64Bit);
	cRendererDeferred::SetGBufferTextureType(eTextureType_2D);
	cGraphics::SetTempFrameBufferTextureType(eTextureType_2D);
	// HPL3 gathers raw shadow depth (official iRenderer::CreateShadowMapData 0xd51790 sets no compare mode)
	OhplGs4EnginePlan plan = ohpl_gs4_engine_plan(SomaGameIdValue());
	if(plan.shadow_map_compare_off)
		iRenderer::SetShadowMapCompare(false);
	// specular split into RG and B+power targets
	if(plan.gbuffer_textures >= 0)
		cRendererDeferred::SetNumOfGBufferTextures(plan.gbuffer_textures);
	if(plan.linear_depth_texture_idx >= 0)
		cRendererDeferred::SetLinearDepthTextureIdx(plan.linear_depth_texture_idx);
	if(plan.depth_in_normal_alpha)
		cRendererDeferred::SetDepthInNormalAlpha(true);
	cMeshLoaderCollada::SetConvertUnitFromAnyTool(true);
	cMeshLoaderCollada::SetUnscaledSkeleton(true);
	cMeshLoaderMSH::mbKeepHpl3Animations = plan.keep_hpl3_animations;

	cRendererDeferred::SetShadowDistanceNone(1e6f);
	cImageManager::SetDefaultFrameSize(cVector2l(1024,1024));

	cEntityLoader_Object::SetSubMeshScaleIncludesModelScale(true);
	cEntityLoader_Object::SetSubMeshInstanceScaleAfterRotation(true);
	cEntityLoader_Object::SetSubMeshMaterials(true);
	cEntityLoader_Object::SetShareBodyShapes(true);
	iLight::SetHpl3Visibility(true);
	cParticleSystem::SetHpl3Color(true);
	iCharacterBody::SetHpl3(true);
	iPhysicsBody::SetHpl3Buoyancy(true);
	cRendererDeferred::SetHpl3SSAO(true);
	cWorld::SetHpl3SkyBox(true);
	cSoundEntityData::SetLazyLoad(true);
	cMaterialType_Translucent::SetLightProbes(true);
	cRendererDeferred::SetHdr(true);
	// newer shaders have no in-shader decode
	cTextureManager::SetHardwareSRGB(plan.hardware_srgb);
	cGpuShaderManager::AddGlobalDefine("UseLinearColorSpaceCorrection");
	cGpuShaderManager::AddGlobalDefine("LinearColorSpaceCorrectionType_Standard");

	// occlusion queries wrongly hide near lights on this driver (near-black render)
	cRendererDeferred::SetOcclusionTestLargeLights(false);

	// before CreateHPLEngine(): renderer ctor loads core_*.dae and would rewrite .msh caches in the Steam install
	cResources::SetForceCacheLoadingAndSkipSaving(true);

	// Never next to the game data; also skips probing SOMA's own (HPL3-format) .msh files
	cResources::SetMeshCacheDir(cSomaFsb::GetCacheDir(_W("meshcache")));

	if (InitEngine() == false)
		return false;

	Log("SOMA game module (%s)\n", msGameName.c_str());

	if (mpEngine->GetHeadlessControl())
	{
		cHeadlessControlServer *pCtrl = mpEngine->GetHeadlessControl();
		ohpl_so_hc_install(&gSomaHc);
		pCtrl->RegisterHandler("lux_entity", cSomaBase_HeadlessCmd_LuxEntity, this);
		pCtrl->RegisterHandler("script_vars", cSomaBase_HeadlessCmd_ScriptVars, this);
		pCtrl->RegisterHandler("imgui_stats", cSomaBase_HeadlessCmd_ImGuiStats, this);
		pCtrl->RegisterHandler("imgui_ops", cSomaBase_HeadlessCmd_ImGuiOps, this);
		pCtrl->RegisterHandler("imgui_cursor", cSomaBase_HeadlessCmd_ImGuiCursor, this);
		pCtrl->RegisterHandler("sound_stats", cSomaBase_HeadlessCmd_SoundStats, this);
		pCtrl->RegisterHandler("body_contacts", cSomaBase_HeadlessCmd_BodyContacts, this);
		pCtrl->RegisterHandler("translucents", cSomaBase_HeadlessCmd_Translucents, this);
		pCtrl->RegisterHandler("uniforms", cSomaBase_HeadlessCmd_Uniforms, this);
		pCtrl->RegisterHandler("pick_entity", cSomaBase_HeadlessCmd_PickEntity, this);
		pCtrl->RegisterHandler("set_entity", cSomaBase_HeadlessCmd_SetEntity, this);
	}

	mpEngine->GetUpdater()->AddGlobalUpdate(hplNew(cSomaToneMapping, ()));

	// Headless sweeps: no splash, no first-run gamma screen.
	if (getenv("OPENHPL_SOMA_SKIP_BOOT") != NULL)
	{
		ProceedPastBoot();
		return true;
	}

	mpSplash = hplNew(cSomaSplash, (mpEngine, this));
	mpEngine->GetUpdater()->AddGlobalUpdate(mpSplash);

	return true;
}

void cSomaBase::OnSplashFinished()
{
	if (cSomaGammaScreen::ShouldShowAndMarkSeen())
	{
		mpGammaScreen = hplNew(cSomaGammaScreen, (mpEngine, this));
		mpEngine->GetUpdater()->AddGlobalUpdate(mpGammaScreen);
		return;
	}

	ProceedPastBoot();
}

void cSomaBase::OnGammaScreenFinished()
{
	ProceedPastBoot();
}

void cSomaBase::ProceedPastBoot()
{
	std::vector<std::string> vTest;
	if (ohpl_gs4_boot_map(getenv("OPENHPL_SOMA_MAP"), getenv("OPENHPL_SOMA_MAP_STARTPOS"),
						  [](void *c, const unsigned char *apStr, size_t alLen) { ((std::vector<std::string> *)c)->emplace_back((const char *)apStr, alLen); },
						  &vTest))
	{
		tString sError;
		if (LoadMap(vTest[0], cVector3f(0, 1.7f, 0), sError, vTest[1]))
			return;
		Error("SOMA: OPENHPL_SOMA_MAP='%s' failed to load (%s)\n", vTest[0].c_str(), sError.c_str());
		mpEngine->Exit();
		return;
	}

	if (cSomaLuxMap::GetCurrent() == NULL)
		LoadScriptMainMenu();
}

void cSomaBase::Exit()
{
	if (mpEngine)
		DestroyHPLEngine(mpEngine);
	mpEngine = NULL;
}

void cSomaBase::Run()
{
	mpEngine->Run();
}

bool cSomaBase::ParseCommandLine(const tString &asCommandline)
{
	ohpl_gs4_init_config_file((const unsigned char *)asCommandline.data(), asCommandline.size(),
							  [](void *c, const uint32_t *apFile, size_t alLen) { ((tWString *)c)->assign((const wchar_t *)apFile, alLen); },
							  &msInitConfigFile);

	return true;
}

bool cSomaBase::InitMainConfig()
{
	cConfigFile *pInitCfg = hplNew(cConfigFile, (msInitConfigFile));
	if (pInitCfg->Load() == false)
	{
		ohpl_gs4_init_config_error((const uint32_t *)msInitConfigFile.data(), msInitConfigFile.size(),
								   [](void *c, const uint32_t *apMsg, size_t alLen) { ((tWString *)c)->assign((const wchar_t *)apMsg, alLen); },
								   &msErrorMessage);
		hplDelete(pInitCfg);
		return false;
	}

	msResourceConfigPath = pInitCfg->GetString("ConfigFiles", "Resources", "resources.cfg");
	msMaterialConfigPath = pInitCfg->GetString("ConfigFiles", "Materials", "materials.cfg");
	msGameName = pInitCfg->GetString("Variables", "GameName", "SOMA");

	hplDelete(pInitCfg);

	return true;
}

void cSomaBase::SetupLogFile()
{
#if defined(__linux__)
	// default hpl.log lands in cwd, the Steam install
	tWString sStateRoot = cPlatform::GetSystemSpecialPath(eSystemPath_XDGStateHome);
	const std::string &sId = SomaGameId();
	tWString sLogFile;
	// per-PID: concurrent headless runs would truncate each other
	ohpl_gs4_paths(2, (const uint32_t *)sStateRoot.data(), sStateRoot.size(), (const unsigned char *)sId.data(), sId.size(),
				   getenv("OPENHPL_HEADLESS_SOCKET") != NULL, (int)getpid(),
				   [](void *c, const uint32_t *apPath, size_t alPath, bool abFile) {
					   tWString sPath((const wchar_t *)apPath, alPath);
					   if(abFile)
						   *(tWString *)c = sPath;
					   else if(cPlatform::FolderExists(sPath) == false)
						   cPlatform::CreateFolder(sPath);
				   },
				   &sLogFile);
	SetLogFile(sLogFile);
#endif
}

bool cSomaBase::InitEngine()
{
	mbUseRealPlayer = ohpl_gs4_use_real_player(getenv("OPENHPL_SOMA_FREECAM"));

	cEngineInitVars vars;
	// FMOD virtualises voices past its 64 (MaxVirtualChannels=1000); OpenAL fails instead
	vars.mSound.mlMaxChannels = 128;
	vars.mSound.mbUseEnvironmentalAudio = true;
	vars.mGraphics.msWindowCaption = msGameName;

	// fullscreen only applies at window creation; after SetLogFile()
	mConfig.Load();
	SomaReadUserScreenConfig(&mConfig);
	vars.mGraphics.mbFullscreen = mConfig.mbFullscreen;

	vars.mGraphics.mvScreenSize = cVector2l(mConfig.mlScreenWidth, mConfig.mlScreenHeight);
	vars.mGraphics.msRenderer = mConfig.msRenderer;
	vars.mGraphics.msColorOutput = mConfig.msColorOutput;
	vars.mGraphics.mfPaperWhite = mConfig.mfHdrPaperWhite;
	vars.mGraphics.mfPeakNits = mConfig.mfHdrPeak;

	mpEngine = CreateHPLEngine(eHplAPI_OpenGL, eHplSetup_All, &vars);
	if (mpEngine == NULL)
	{
		msErrorMessage = _W("Could not create HPL engine!");
		return false;
	}
	SomaApplyWindowMode(&mConfig);

	mpEngine->GetResources()->LoadResourceDirsFile(msResourceConfigPath);
	mpEngine->GetPhysics()->LoadSurfaceData(msMaterialConfigPath);

	RegisterSomaLoaders(mpEngine->GetResources());
	SomaApplyTextureConfig();

	mpScriptRuntime = hplNew(cSomaScriptRuntime, ());
	if (mpScriptRuntime->Init(cString::To8Char(cPlatform::GetWorkingDir())))
	{
		mpLuxGame = new cSomaLuxGame(mpScriptRuntime);
		mpLuxGame->Load();
		mpLuxUpdater = hplNew(cSomaLuxUpdater, ());
		mpEngine->GetUpdater()->AddGlobalUpdate(mpLuxUpdater);
	}
	else
	{
		hplDelete(mpScriptRuntime);
		mpScriptRuntime = NULL;
	}

	mpEngine->GetSound()->GetLowLevel()->SetVolume(mConfig.mfMasterVolume);
	mpEngine->GetGraphics()->GetLowLevel()->SetGammaCorrection(mConfig.mfGamma);
	mpEngine->SetDevHudActive(mConfig.mbDevHud);
	mpEngine->GetGraphics()->GetLowLevel()->SetVsyncActive(mConfig.mbVSync, false);

	return true;
}

void cSomaBase::LoadScriptMainMenu()
{
	tString sError, sMenu = GetInitConfigString("MainMenu", "File");
	ohpl_gs4_menu_map((const unsigned char *)sMenu.data(), sMenu.size(),
					  [](void *c, const unsigned char *apStr, size_t alLen) { ((tString *)c)->assign((const char *)apStr, alLen); }, &sMenu);
	if (LoadMap(sMenu, cVector3f(0), sError, "*") == false)
		Error("SOMA: main menu failed (%s)\n", sError.c_str());
}

tString cSomaBase::GetInitConfigString(const tString &asLevel, const tString &asName)
{
	cConfigFile cfg(msInitConfigFile);
	return cfg.Load() ? cfg.GetString(asLevel, asName, "") : "";
}

bool cSomaBase::LoadMap(const tString &asMapFile, const cVector3f &avStartPos, tString &asErrorOut,
						 const tString &asStartPosName)
{
	if (mfGameStartTime < 0)
		mfGameStartTime = mpEngine->GetGameTime();
	unsigned long lStart = cPlatform::GetApplicationTime();
	cWorld *pNewWorld = SomaTakePreloadedWorld(asMapFile, &gsLoadReport);
	if (pNewWorld == NULL)
	{
		pNewWorld = mpEngine->GetScene()->LoadWorld(asMapFile, 0);
		gsLoadReport = cWorldLoaderHpm::GetLastLoadReportJson();
	}
	if (pNewWorld == NULL)
	{
		asErrorOut = "Could not load map '" + asMapFile + "'";
		return false;
	}

	if (mpLuxMap)
	{
		mpLuxMap->OnLeave();
		if (mpLuxGame)
			mpLuxGame->LeaveMap(mpLuxMap);
		hplDelete(mpLuxMap);
		mpLuxMap = NULL;
	}
	if (mbResetOnMapLeave && mpLuxGame)
		mpLuxGame->ResetScriptables();
	mbResetOnMapLeave = false;

	if (mpTestWorld) mpEngine->GetScene()->DestroyWorld(mpTestWorld);
	mpTestWorld = pNewWorld;
	cSomaToneMapping::Get()->OnMapLoaded(mpTestWorld);

	// cUpdater has no remove, so the camera, viewport and controller are reused
	if (mpDebugCamera == NULL)
	{
		mpDebugCamera = mpEngine->GetScene()->CreateCamera(eCameraMoveMode_Fly);
		mpDebugCamera->SetFarClipPlane(200.0f);
		mpDebugViewport = mpEngine->GetScene()->CreateViewport(mpDebugCamera, mpTestWorld, true);
		mpDebugViewport->SetPostEffectComposite(cSomaPostEffects::GetViewportComposite());
		mpEngine->GetScene()->SetCurrentListener(mpDebugViewport);
	}
	else
	{
		mpDebugViewport->SetWorld(mpTestWorld);
	}

	// Each new viewport's cRenderSettings starts with FXAA off
	SomaApplyRenderConfig(mpDebugViewport);
	// CHC occlusion culling reads queries back synchronously: 0.1 fps and everything culled on AGX
	mpDebugViewport->GetRenderSettings()->mbUseOcclusionCulling = false;
	mpDebugViewport->GetRenderSettings()->mbUseDelayedOcclusionCulling = true;

	cSomaLuxPlayer *pPlayer = cSomaLuxPlayer::Get();
	if (mbUseRealPlayer)
	{
		if (pPlayer)
			pPlayer->SetCamera(mpDebugCamera);
	}
	else
	{
		if (mpDebugCameraController == NULL)
		{
			mpDebugCameraController = hplNew(cDebugFreeCamera, (mpDebugCamera, mpEngine->GetInput()));
			mpEngine->GetUpdater()->AddGlobalUpdate(mpDebugCameraController);
		}
	}

	if (pNewWorld->GetPhysicsWorld())
	{
		// Doors and drawers are held by their joints; contacts with the static frame they are
		// mounted in and what rests against it would pin them with friction
		static cSomaJointFrameFilter gFrameFilter;
		gFrameFilter.mmapIgnored.clear();
		std::vector<iPhysicsBody*> vStatic;
		cVector3f vWorldMin(100), vWorldMax(-100);
		cPhysicsBodyIterator staticIt = pNewWorld->GetPhysicsWorld()->GetBodyIterator();
		while (staticIt.HasNext())
		{
			iPhysicsBody *pBody = staticIt.Next();
			if (pBody->GetMass() > 0 || !pBody->GetCollide()) continue;
			vStatic.push_back(pBody);
			cMath::ExpandAABB(vWorldMin, vWorldMax, pBody->GetBoundingVolume()->GetMin(), pBody->GetBoundingVolume()->GetMax());
		}
		// HPL3 sizes the world from static colliders; the renderable bounds include garbage decals (02_03)
		pNewWorld->GetPhysicsWorld()->SetWorldSize(vWorldMin - 10, vWorldMax + 10);
		cPhysicsJointIterator frameIt = pNewWorld->GetPhysicsWorld()->GetJointIterator();
		while (frameIt.HasNext())
		{
			iPhysicsJoint *pJoint = frameIt.Next();
			iPhysicsBody *pChild = pJoint->GetChildBody();
			if (pChild == NULL || pChild->GetMass() <= 0 || (pJoint->GetParentBody() && pJoint->GetParentBody()->GetMass() > 0))
				continue;
			cBoundingVolume *pBV = pChild->GetBoundingVolume();
			cVector3f vMin = pBV->GetMin() - 0.02f, vMax = pBV->GetMax() + 0.02f;
			for (iPhysicsBody *pStatic : vStatic)
			{
				cBoundingVolume *pOther = pStatic->GetBoundingVolume();
				if (cMath::CheckAABBIntersection(vMin, vMax, pOther->GetMin(), pOther->GetMax()))
					gFrameFilter.mmapIgnored[pChild].insert(pStatic);
			}
			if (gFrameFilter.mmapIgnored.count(pChild))
				pChild->AddBodyCallback(&gFrameFilter);
		}
	}

	cVector3f vAreaPos = avStartPos;
	float fAreaYaw = 0;
	bool bFoundArea = false;
	bool bCrouching = false;
	int lStartArea = ohpl_gs4_start_area((const unsigned char *)asStartPosName.data(), asStartPosName.size());
	if (lStartArea != 0)
	{
		// "*" = the map's first PlayerStart area
		cStartPosEntity *pStartPos = lStartArea == 1 ? NULL : pNewWorld->GetStartPosEntity(asStartPosName);
		if (pStartPos == NULL)
		{
			if (lStartArea == 2)
				Log("SOMA: map '%s' has no PlayerStart Area named '%s', using the first\n", asMapFile.c_str(), asStartPosName.c_str());
			pStartPos = pNewWorld->GetFirstStartPosEntityByName();
		}
		if (pStartPos)
		{
			vAreaPos = pStartPos->GetWorldMatrix().GetTranslation();
			fAreaYaw = SomaStartYaw(pStartPos->GetWorldMatrix());
			bFoundArea = true;
			bCrouching = pStartPos->mbCrouching;
		}
	}

	cVector3f vCamPos = bFoundArea ? (vAreaPos + cVector3f(0, 0.5f, 0)) : avStartPos;
	mpDebugCamera->SetPosition(vCamPos);
	mpDebugCamera->SetPitch(0);
	mpDebugCamera->SetYaw(fAreaYaw);

	if (mpScriptRuntime)
	{
		tWString sHpm = mpEngine->GetResources()->GetFileSearcher()->GetFilePath(asMapFile);
		mpLuxMap = hplNew(cSomaLuxMap, (mpTestWorld, asMapFile));
		cSomaLuxMap::SetCurrent(mpLuxMap);
		unsigned long lScript = cPlatform::GetApplicationTime();
		bool bScript = sHpm != _W("") && mpLuxMap->CreateScript(mpScriptRuntime, cString::To8Char(cString::SetFileExtW(sHpm, _W("hps"))));
		Log("SOMA: map script compiled in %lu ms (world %lu ms)\n", cPlatform::GetApplicationTime() - lScript, lScript - lStart);
		if (bScript)
		{
			if (mpLuxGame)
			{
				mpLuxGame->PreloadData(mpLuxMap);
				// FMOD keeps these resident; parsing them on first use stalls a frame.
				cSomaSoundEvents::Get()->PreloadProject("Player");
				cSomaSoundEvents::Get()->PreloadProject("Interface");
				mpLuxGame->EnterMap(mpLuxMap);
				if (pPlayer && mbUseRealPlayer)
					pPlayer->PlaceAtStart(vAreaPos, fAreaYaw, bCrouching);
			}
			cSomaSaveHandler::OnMapEnter(asMapFile, asStartPosName);
			bool bLoaded = cSomaSaveHandler::ApplyPendingState();
			if (bLoaded == false)
				mpLuxMap->Setup();
			if (bLoaded && mpLuxGame)
				mpLuxGame->ModulesMapEnter(mpLuxMap);
			bool bFirstTime = msetVisitedMaps.insert(asMapFile).second;
			mpLuxMap->OnEnter(bLoaded == false, bFirstTime);
		}
		mpScriptRuntime->LogStubReport(40);
	}
	Log("SOMA: map '%s' entered in %lu ms\n", asMapFile.c_str(), cPlatform::GetApplicationTime() - lStart);
	return true;
}
